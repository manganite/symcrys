//! The symmetry elements of a plane group (`docs/conventions.md`, "Plane groups"): its
//! rotation points with the highest n of a rotation about each, and its mirror and glide lines,
//! exact in the basis of the setting, once modulo the lattice or every translate that meets a box.
//! Drawing them stays with the applications.

use crate::catalogue::{Cache, PlaneGroup, Setting};
use crate::error::{Error, Result};
use crate::lattice::{Coordinates, Uvw};
use crate::math::exact::BigFraction;
use crate::math::wide::BigInt;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic};
use crate::tolerances::SYMMETRY_ELEMENTS;

use super::AffineOperationKind;

/// A rotation point of a plane group: the symmetry element of its rotations about a point (ITA
/// 2016 Table 2.1.2.1, p. 145).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct RotationPoint {
    /// The highest n of an n-fold rotation about it: 2, 3, 4 or 6.
    pub n: u8,
    /// Its location, in the basis of the setting.
    pub point: Vector<Rational, 2>,
}

/// Whether a line of a plane group is a mirror line or a glide line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum LineKind {
    /// A mirror line, the line of a reflection.
    Mirror,
    /// A glide line, the line of a glide reflection whose glide vector is no lattice vector.
    Glide,
}

/// A mirror or glide line of a plane group (ITA 2016 Table 2.1.2.1, p. 145).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct SymmetryLine {
    /// Mirror or glide.
    pub kind: LineKind,
    /// The line as a coordinate doublet, as
    /// [`AffineOperationDescription::location`](super::AffineOperationDescription::location)
    /// writes it (`1/4,y`, `x,x+1/2`): its column is the direction of the line, the shortest
    /// lattice vector along it with its first non-zero component positive, and its constant the
    /// point where the line meets y = 0, or x = 0 for a line along a.
    pub location: Coordinates<2>,
    /// The normal of the line in the lattice basis, as the
    /// [`axis`](super::OperationDescription::axis) of the reflection.
    pub normal: Uvw<2>,
    /// For a glide line its glide vector s·d along the direction d, the one with 0 < s < 1 of
    /// the glide reflections about it; none for a mirror line.
    pub glide: Option<Vector<Rational, 2>>,
}

impl SymmetryLine {
    /// The direction of the line, the non-zero column of [`location`](Self::location).
    pub fn direction(&self) -> Uvw<2> {
        let rows = self.location.linear.rows();
        let column = usize::from(rows[0][0] == 0 && rows[1][0] == 0);
        Uvw([rows[0][column], rows[1][column]])
    }

    /// The point of the line where it meets y = 0, or x = 0 for a line along a: the constant of
    /// [`location`](Self::location).
    #[must_use]
    pub fn point(&self) -> Vector<Rational, 2> {
        self.location.constant
    }
}

/// The symmetry elements of a plane group: its rotation points, by descending n, then by y and
/// x; and its mirror and glide lines, by direction, then by the coordinate of their point that is
/// not 0, mirror before glide.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct PlaneSymmetryElements {
    /// The rotation points.
    pub rotation_points: Vec<RotationPoint>,
    /// The mirror and glide lines.
    pub lines: Vec<SymmetryLine>,
}

const OPERATION: &str = "symmetry elements of a plane group";

const DATA: &str = "the operations of the plane catalogue are small exact data";

fn r(n: i64) -> Rational {
    Rational::integer(n).expect(DATA)
}

/// A line class: the lines {x : (−`d_y`, `d_x`)·x = c + k·step}, k ∈ ℤ, its lattice translates,
/// with the glide s·d of each of them.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LineClass {
    direction: [i64; 2],
    normal: Uvw<2>,
    /// The glide parameter s modulo 1, 0 for a mirror line.
    s: Rational,
    /// The offset of one translate.
    c: Rational,
    /// The step of c between the translates: 1, or a fraction of it under a centring.
    step: Rational,
}

impl LineClass {
    /// The translate with the offset c, exact: c can exceed the integers where the point of the
    /// line, `c/d_x` or `−c/d_y`, does not.
    fn line(&self, c: &BigFraction) -> Result<SymmetryLine> {
        let d = self.direction;
        let exact = |n: i64| BigFraction::of(r(n));
        let zero = exact(0);
        let point = if d[1] == 0 {
            Vector::new([
                Rational::ZERO,
                c.div(&exact(d[0]))
                    .expect("d₀ ≠ 0")
                    .to_rational(OPERATION)?,
            ])
        } else {
            let x = zero.sub(c).div(&exact(d[1])).expect("d₁ ≠ 0");
            Vector::new([x.to_rational(OPERATION)?, Rational::ZERO])
        };
        let column = usize::from(d[0] == 0);
        let linear = Matrix::new(std::array::from_fn(|i| {
            std::array::from_fn(|j| if j == column { d[i] } else { 0 })
        }));
        let glide = if self.s.is_zero() {
            None
        } else {
            Some(Vector::new([
                self.s.checked_mul(r(d[0]))?,
                self.s.checked_mul(r(d[1]))?,
            ]))
        };
        Ok(SymmetryLine {
            kind: if glide.is_some() {
                LineKind::Glide
            } else {
                LineKind::Mirror
            },
            location: Coordinates {
                linear,
                constant: point,
            },
            normal: self.normal,
            glide,
        })
    }
}

/// x modulo m > 0, in [0, m).
fn modulo(x: Rational, m: Rational) -> Result<Rational> {
    let q = x.checked_div(m)?.floor();
    x.checked_sub(r(q).checked_mul(m)?)
}

/// The step of the offset of a line along d under the centrings: 1, or the least non-zero shift
/// (−`d_y`, `d_x`)·τ modulo 1 of a centring τ.
fn line_step(d: [i64; 2], centrings: &[Vector<Rational, 2>]) -> Rational {
    let mut step = r(1);
    for tau in centrings {
        let shift = r(-d[1])
            .checked_mul(tau[0])
            .and_then(|a| a.checked_add(r(d[0]).checked_mul(tau[1])?))
            .expect(DATA)
            .fract();
        if !shift.is_zero() && shift < step {
            step = shift;
        }
    }
    step
}

/// The offset of a line class, one for all its translates: of the translates c + k·step the one
/// whose point on y = 0 lies in [0, `step/|d_y|`), nearest to 0 from above; for a line along a,
/// whose point on x = 0 lies in [0, step).
fn class_offset(d: [i64; 2], c: Rational, step: Rational) -> Rational {
    let reduced = modulo(c, step).expect(DATA);
    if d[1] == 0 {
        return reduced;
    }
    // x = −c/d_y; c − m·step moves x by m·step/d_y.
    let x = (-reduced).checked_div(r(d[1])).expect(DATA);
    let period = step.checked_div(r(d[1].abs())).expect(DATA);
    let shifted = modulo(x, period).expect(DATA);
    (-shifted).checked_mul(r(d[1])).expect(DATA)
}

/// Of the points p + τ modulo 1 of a class under the centrings, the least by y, then x.
fn class_point(p: Vector<Rational, 2>, centrings: &[Vector<Rational, 2>]) -> Vector<Rational, 2> {
    let mut best = p.fract();
    for tau in centrings {
        let q = p.checked_add(tau).expect(DATA).fract();
        if (q[1], q[0]) < (best[1], best[0]) {
            best = q;
        }
    }
    best
}

/// The elements of a plane group once modulo its lattice and centring: the rotation points in
/// [0, 1)², the least of each class (by y, then x), and one translate of each line class.
///
/// Each element is the symmetry element of an operation (W, w + t) for an element (W, w) of the
/// group and a lattice translation t. Every element modulo the lattice meets the cell [0, 1]², and
/// the shifts |tᵢ| ≤ 3 reach all of those: a centre p in the cell has t = (I − W)p − w with the
/// entries of I − W at most 2 on the diagonal and 1 off it, so (I − W)p lies in [−2, 3]²; a line
/// through p in the cell with its glide g, |gᵢ| ≤ 1, has t = (I − W)p + g − w, where for a
/// reflection (I − W)p lies in [−1, 2]².
fn classes(setting: Setting<PlaneGroup>) -> (&'static [RotationPoint], &'static [LineClass]) {
    let (rotations, lines) =
        CLASSES.get(setting.key(), |group| find_classes(group.default_setting()));
    (rotations, lines)
}

/// The classes of [`classes`], computed.
fn find_classes(setting: Setting<PlaneGroup>) -> (Vec<RotationPoint>, Vec<LineClass>) {
    let centrings = setting.key().centring_translations();
    let mut rotations: Vec<RotationPoint> = Vec::new();
    let mut lines: Vec<LineClass> = Vec::new();
    for op in setting.operations() {
        for t0 in -3..=3 {
            for t1 in -3..=3 {
                let shift = Vector::new([r(t0), r(t1)]);
                let shifted = AffineOp::new(
                    *op.linear_part(),
                    op.translation_part().checked_add(&shift).expect(DATA),
                    NonMagnetic,
                )
                .expect(DATA);
                let d = shifted.describe().expect(DATA);
                match d.kind {
                    AffineOperationKind::Rotation => {
                        let p = d.location.expect("a rotation has a centre").constant;
                        let inside = p
                            .components()
                            .iter()
                            .all(|x| *x >= Rational::ZERO && *x <= r(1));
                        if !inside {
                            continue;
                        }
                        let p = class_point(p, centrings);
                        match rotations.iter_mut().find(|x| x.point == p) {
                            Some(known) => known.n = known.n.max(d.linear.n),
                            None => rotations.push(RotationPoint {
                                n: d.linear.n,
                                point: p,
                            }),
                        }
                    }
                    AffineOperationKind::Reflection | AffineOperationKind::GlideReflection => {
                        let direction = d.line_direction().expect("a reflection has a line").0;
                        let p = d.location.expect("a reflection has a line").constant;
                        let g = d.intrinsic_translation.unwrap_or(Vector::zero());
                        // g = s·d, s modulo 1: a lattice translation along the line changes
                        // nothing.
                        let k = usize::from(direction[0] == 0);
                        let s = g[k].checked_div(r(direction[k])).expect(DATA).fract();
                        let step = line_step(direction, centrings);
                        let c = r(-direction[1])
                            .checked_mul(p[0])
                            .and_then(|a| a.checked_add(r(direction[0]).checked_mul(p[1])?))
                            .expect(DATA);
                        let class = LineClass {
                            direction,
                            normal: d.linear.axis.expect("a reflection has a normal"),
                            s,
                            c: class_offset(direction, c, step),
                            step,
                        };
                        if !lines.iter().any(|l| {
                            l.direction == class.direction && l.c == class.c && l.s == class.s
                        }) {
                            lines.push(class);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    (rotations, lines)
}

/// The order of the output: rotation points by descending n, then by y and x; lines by direction,
/// then by the coordinate of their point that is not 0, mirror before glide.
fn sorted(mut elements: PlaneSymmetryElements) -> PlaneSymmetryElements {
    elements.rotation_points.sort_by(|a, b| {
        b.n.cmp(&a.n)
            .then((a.point[1], a.point[0]).cmp(&(b.point[1], b.point[0])))
    });
    let parameter = |l: &SymmetryLine| {
        let p = l.point();
        if l.direction().0[1] == 0 { p[1] } else { p[0] }
    };
    let glide = |l: &SymmetryLine| -> Rational {
        let d = l.direction().0;
        let k = usize::from(d[0] == 0);
        l.glide.map_or(Rational::ZERO, |g| {
            g[k].checked_div(r(d[k]))
                .expect("a glide vector along its direction")
        })
    };
    elements.lines.sort_by(|a, b| {
        a.direction()
            .0
            .cmp(&b.direction().0)
            .then_with(|| parameter(a).cmp(&parameter(b)))
            .then_with(|| glide(a).cmp(&glide(b)))
    });
    elements
}

static ELEMENTS: Cache<PlaneGroup, PlaneSymmetryElements> = Cache::new();

static CLASSES: Cache<PlaneGroup, (Vec<RotationPoint>, Vec<LineClass>)> = Cache::new();

/// The integer as an `i128`, if it is one.
fn wide_integer(n: &BigInt) -> Option<i128> {
    let magnitude = i128::try_from(n.magnitude_u128()?).ok()?;
    Some(if n.is_negative() {
        -magnitude
    } else {
        magnitude
    })
}

/// The bounds of the integers k with lo ≤ base + k·step ≤ hi, an empty range where there are
/// none; in exact fractions, so that no value on the way overflows. The corners of a box are below
/// 2⁶³ in magnitude, a value (−`d_y`, `d_x`)·x at a corner below 3·2⁶³, the base below 2 and the
/// step at least 1/2, so the bounds are below 2⁶⁶, far inside `i128`.
fn range(lo: &BigFraction, hi: &BigFraction, base: Rational, step: Rational) -> (i128, i128) {
    let step = BigFraction::of(step);
    let base = BigFraction::of(base);
    let quotient = |x: &BigFraction| x.sub(&base).div(&step).expect("a step is not zero");
    let zero = BigFraction::of(Rational::ZERO);
    // ⌈x⌉ = −⌊−x⌋.
    let first = zero.sub(&quotient(lo)).floor_quotient(1).neg();
    let last = quotient(hi).floor_quotient(1);
    let bound =
        |n: &BigInt| wide_integer(n).expect("the bounds of a box of the catalogue fit in i128");
    (bound(&first), bound(&last))
}

fn count((first, last): (i128, i128)) -> u128 {
    u128::try_from(last - first + 1).unwrap_or(0)
}

impl Setting<PlaneGroup> {
    /// The symmetry elements, each once modulo the lattice translations, the centring included, as
    /// ITA describes them (ITA 2016 Chapter 2.2, pp. 176–192; `cm`: the mirror line `0,y` and the
    /// glide line `1/4,y`): every rotation point in [0, 1)² with the highest n of a rotation about
    /// it, the least of those a centring relates, and every mirror and glide line, the translate
    /// whose point lies nearest to 0 from above. A line that carries a glide reflection whose glide
    /// is no lattice vector is a glide line, with its shortest glide vector along the line.
    ///
    /// ```
    /// use symcrys_next::LineKind;
    /// use symcrys_next::plane_groups::PlaneGroup;
    ///
    /// let cm = PlaneGroup::Cm.default_setting().symmetry_elements();
    /// assert!(cm.rotation_points.is_empty());
    /// let lines: Vec<String> = cm.lines.iter().map(|l| l.location.to_string()).collect();
    /// assert_eq!(lines, ["0,y", "1/4,y"]);
    /// assert_eq!(cm.lines[1].kind, LineKind::Glide);
    /// ```
    ///
    /// # Panics
    ///
    /// Where an operation of the catalogue is not described, a fault of the crate: its operations
    /// are small exact data.
    pub fn symmetry_elements(self) -> &'static PlaneSymmetryElements {
        ELEMENTS.get(self.key(), |_| {
            let (rotation_points, classes) = classes(self);
            let rotation_points = rotation_points.to_vec();
            let lines = classes
                .iter()
                .map(|l| l.line(&BigFraction::of(l.c)).expect(DATA))
                .collect();
            sorted(PlaneSymmetryElements {
                rotation_points,
                lines,
            })
        })
    }

    /// Every lattice translate of the symmetry elements that meets the box with the corners
    /// `lower` and `upper` (lower ≤ upper in each coordinate; a line or a point of the plane
    /// also), boundary included: the rotation points inside it, and the lines that cross or touch
    /// it, as their translates, not clipped, since clipping is drawing. Sorted as
    /// [`symmetry_elements`](Self::symmetry_elements) sorts them. The number of elements is
    /// counted exactly before any is listed.
    ///
    /// ```
    /// use symcrys_next::{Rational, Vector};
    /// use symcrys_next::plane_groups::PlaneGroup;
    ///
    /// let p4 = PlaneGroup::P4.default_setting();
    /// let one = Vector::new([Rational::integer(1)?; 2]);
    /// let cell = p4.symmetry_elements_in(Vector::zero(), one)?;
    /// // The fourfold points at the corners and the centre, the twofold ones on the edges.
    /// assert_eq!(cell.rotation_points.iter().filter(|p| p.n == 4).count(), 5);
    /// assert_eq!(cell.rotation_points.iter().filter(|p| p.n == 2).count(), 4);
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where a coordinate of `lower` exceeds that of `upper`;
    /// [`Error::ElementsExceeded`] where the box meets more than
    /// [`SYMMETRY_ELEMENTS`] elements;
    /// [`Error::Overflow`] where a coordinate of an element listed does not fit; the count and the
    /// values on the way to it are exact.
    ///
    /// # Panics
    ///
    /// As [`symmetry_elements`](Self::symmetry_elements); where a bound of a range of translates
    /// does not fit in `i128`, a fault of the crate: the bounds are below 2⁶⁶.
    pub fn symmetry_elements_in(
        self,
        lower: Vector<Rational, 2>,
        upper: Vector<Rational, 2>,
    ) -> Result<PlaneSymmetryElements> {
        if lower[0] > upper[0] || lower[1] > upper[1] {
            return Err(Error::InvalidInput {
                operation: OPERATION,
                reason: "the lower corner of the box exceeds its upper corner in a coordinate",
            });
        }
        let (rotations, classes) = classes(self);
        let mut taus = vec![Vector::zero()];
        taus.extend_from_slice(self.key().centring_translations());
        let one = r(1);
        let exact = |v: Vector<Rational, 2>| v.components().map(BigFraction::of);
        let (low, high) = (exact(lower), exact(upper));
        // The ranges of the lattice translates, counted first, in exact fractions.
        let mut points = Vec::new();
        for rotation in rotations {
            for tau in &taus {
                let base = rotation.point.checked_add(tau)?;
                let i = range(&low[0], &high[0], base[0], one);
                let j = range(&low[1], &high[1], base[1], one);
                if count(i) > 0 && count(j) > 0 {
                    points.push((rotation.n, base, i, j));
                }
            }
        }
        let mut translates = Vec::new();
        for class in classes {
            let d = class.direction;
            // (−d_y, d_x)·x over the corners of the box.
            let mut values = Vec::with_capacity(4);
            for x in [&low[0], &high[0]] {
                for y in [&low[1], &high[1]] {
                    values.push(
                        BigFraction::of(r(-d[1]))
                            .mul(x)
                            .add(&BigFraction::of(r(d[0])).mul(y)),
                    );
                }
            }
            let order = |a: &&BigFraction, b: &&BigFraction| a.cmp_value(b);
            let lo = values.iter().min_by(order).expect("four corners");
            let hi = values.iter().max_by(order).expect("four corners");
            let k = range(lo, hi, class.c, class.step);
            if count(k) > 0 {
                translates.push((class, k));
            }
        }
        let total = points
            .iter()
            .map(|&(_, _, i, j)| count(i).saturating_mul(count(j)))
            .chain(translates.iter().map(|&(_, k)| count(k)))
            .fold(0_u128, u128::saturating_add);
        if total > SYMMETRY_ELEMENTS as u128 {
            return Err(Error::ElementsExceeded {
                count: total,
                bound: SYMMETRY_ELEMENTS,
            });
        }
        let mut elements = PlaneSymmetryElements::default();
        for (n, base, (i0, i1), (j0, j1)) in points {
            for i in i0..=i1 {
                for j in j0..=j1 {
                    // base + (i, j) in exact fractions: i can be −2⁶³ where the point fits.
                    let shifted = |b: Rational, k: i128| {
                        BigFraction::of(b)
                            .add(&BigFraction::integer(&BigInt::from_i128(k)))
                            .to_rational(OPERATION)
                    };
                    let point = Vector::new([shifted(base[0], i)?, shifted(base[1], j)?]);
                    elements.rotation_points.push(RotationPoint { n, point });
                }
            }
        }
        for (class, (k0, k1)) in translates {
            for k in k0..=k1 {
                // c + k·step in exact fractions: k·step can exceed the integers where c + k·step
                // does not.
                let c = BigFraction::of(class.c).add(
                    &BigFraction::integer(&BigInt::from_i128(k)).mul(&BigFraction::of(class.step)),
                );
                elements.lines.push(class.line(&c)?);
            }
        }
        Ok(sorted(elements))
    }
}

#[cfg(test)]
mod tests;

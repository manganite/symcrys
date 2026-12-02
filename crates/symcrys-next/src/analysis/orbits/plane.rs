//! Site symmetry, orbits and Wyckoff positions of the points of a plane group, modulo the lattice
//! ℤ², in the basis of the conventional cell (symcrys `docs/conventions.md`, "Plane groups",
//! "Points").
//!
//! An exact point is decided exactly. A point in floating point is set onto the Wyckoff position
//! it lies on within a tolerance, per coordinate modulo the lattice: the most special position
//! within the tolerance, the nearest of those of equal multiplicity; its site symmetry and orbit
//! are those of the point set there, so that the three questions never disagree.

use super::OrbitEntry;
use crate::analysis::elements::plane::{PlaneElement, fixing_translation, reduced_image};
use crate::analysis::wyckoff::AffineWyckoffPosition;
use crate::analysis::wyckoff::plane::{place, position_of};
use crate::catalogue::{PlaneGroup, Setting};
use crate::error::{Error, Result};
use crate::math::{Matrix, Rational, Vector};
use crate::op::AffineOp;
use crate::tolerances::{Points, Tolerance};

const OPERATION: &str = "site symmetry and orbit of a point";

mod sealed {
    use crate::catalogue::{PlaneGroup, Setting};
    use crate::error::Result;
    use crate::math::Vector;
    use crate::op::AffineOp;
    use crate::tolerances::{Points, Tolerance};

    /// Where a point lies: its position, the point modulo the lattice (set onto its element for
    /// a point in floating point) and its site symmetry with the lattice translations.
    pub struct Located<P, const N: usize> {
        pub position: usize,
        pub point: P,
        pub operations: Vec<usize>,
        pub translations: Vec<Vector<i64, N>>,
    }

    /// What the analyses ask of a point; not part of the public interface.
    pub trait Point<const N: usize>: Sized + Copy {
        /// The Wyckoff position, the point and its site symmetry in a plane group.
        fn locate(
            self,
            setting: Setting<PlaneGroup>,
            tolerance: Tolerance<Points>,
        ) -> Result<Located<Self, N>>;

        /// The image W·x + w modulo the lattice, in [0, 1)ᴺ.
        fn image(&self, op: &AffineOp<N>) -> Result<Self>;
    }
}

/// A point of the plane, in the basis of the conventional cell: exact, a [`Vector<Rational, 2>`],
/// decided exactly; or in floating point, a [`Vector<f64, 2>`], decided within a tolerance
/// ([`Tolerance<Points>`]). `N` is the dimension.
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Point<const N: usize>: sealed::Point<N> + PartialEq + std::fmt::Debug {}

impl Point<2> for Vector<Rational, 2> {}
impl Point<2> for Vector<f64, 2> {}

/// The site symmetry of a point of a group with a lattice of translations: the operations of the
/// group that map it onto itself modulo the lattice, a subgroup, each with the lattice translation
/// that makes it fix the point. `N` is the dimension, `P` the kind of point ([`Point`]).
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct AffineSiteSymmetry<const N: usize, P> {
    /// The point modulo the lattice, in [0, 1)ᴺ: an exact point as given; a point in floating
    /// point set onto the element of its Wyckoff position, which removes its deviation within the
    /// tolerance.
    pub point: P,
    /// The 0-based indices of the operations in [`operations`](Setting::operations), ascending:
    /// those whose W·x + w differs from the point x by a lattice vector.
    pub operations: Vec<usize>,
    /// Per operation (W, w), in the same order, the lattice translation t with W·x + w + t = x:
    /// the operations of the site-symmetry group are (W, w + t).
    pub translations: Vec<Vector<i64, N>>,
    /// The number of points in the conventional cell equivalent to it, the centring included: the
    /// order of the group divided by that of the site symmetry.
    pub multiplicity: usize,
    /// Whether it lies in the general position: its site symmetry is the identity alone.
    pub general: bool,
}

/// A coordinate modulo the lattice, in [0, 1): x − ⌊x⌋, one rounding to the nearest double, exact
/// for x ≥ 0 and for a negative x whose fractional part is a double; a number just below 0, whose
/// difference from its floor rounds to 1, gives 0, and −0 gives 0.
fn mod1(x: f64) -> f64 {
    let r = x - x.floor();
    if r >= 1.0 { 0.0 } else { r + 0.0 }
}

/// The site symmetry of a point of [0, 1)² that lies on `element` (none for the general position),
/// with the lattice translations of the operations, from the point in floating point.
fn site_of(
    setting: Setting<PlaneGroup>,
    element: Option<&PlaneElement>,
    q: &Vector<f64, 2>,
) -> Result<(Vec<usize>, Vec<Vector<i64, 2>>)> {
    let ops = setting.operations();
    let operations: Vec<usize> = match element {
        None => vec![usize::from(setting.group().identity())],
        Some(e) => (0..ops.len())
            .filter(|&i| {
                e.is_fixed_by(&ops[i])
                    .expect("the elements of a plane group are small exact data")
            })
            .collect(),
    };
    let translations = operations
        .iter()
        .map(|&i| {
            // W·q + w lies within rounding of q + an integer vector of small components.
            let image = ops[i].point_f64(q)?;
            #[allow(clippy::cast_possible_truncation)]
            let t = [0, 1].map(|k| (q[k] - image[k]).round() as i64);
            Ok(Vector::new(t))
        })
        .collect::<Result<_>>()?;
    Ok((operations, translations))
}

impl sealed::Point<2> for Vector<f64, 2> {
    fn locate(
        self,
        setting: Setting<PlaneGroup>,
        tolerance: Tolerance<Points>,
    ) -> Result<sealed::Located<Self, 2>> {
        if !self.components().iter().all(|x| x.is_finite()) {
            return Err(Error::NotFinite {
                operation: OPERATION,
            });
        }
        let placed = place(setting, self.map(mod1), tolerance);
        let point = placed.point.map(mod1);
        let (operations, translations) = site_of(setting, placed.element.as_ref(), &point)?;
        Ok(sealed::Located {
            position: placed.position,
            point,
            operations,
            translations,
        })
    }

    fn image(&self, op: &AffineOp<2>) -> Result<Self> {
        Ok(op.point_f64(self)?.map(mod1))
    }
}

impl sealed::Point<2> for Vector<Rational, 2> {
    fn locate(
        self,
        setting: Setting<PlaneGroup>,
        _tolerance: Tolerance<Points>,
    ) -> Result<sealed::Located<Self, 2>> {
        let x = self.fract();
        let ops = setting.operations();
        let mut operations = Vec::new();
        let mut translations = Vec::new();
        for (i, op) in ops.iter().enumerate() {
            if let Some(t) = fixing_translation(op, &x)? {
                operations.push(i);
                translations.push(t);
            }
        }
        let position = if operations.len() == 1 {
            0
        } else {
            // A rotation fixes a point; a site group without one is {1, m}, the point on the line
            // of the reflection, (I − W)·x = w + t.
            let rotation = operations.iter().any(|&i| {
                let w = ops[i].linear_part();
                w.det() == Ok(1) && *w != Matrix::identity()
            });
            let element = if rotation {
                PlaneElement::Point(x)
            } else {
                let (i, t) = operations
                    .iter()
                    .zip(&translations)
                    .find(|&(&i, _)| ops[i].linear_part().det() == Ok(-1))
                    .expect("a site group of order 2 without a rotation holds a reflection");
                let [[a, b], [c, d]] = *ops[*i].linear_part().rows();
                let m = [[1 - a, -b], [-c, 1 - d]];
                let k = usize::from(m[0] == [0, 0]);
                let v = ops[*i].translation_part()[k].checked_add(Rational::integer(t[k])?)?;
                PlaneElement::line(m[k], v)?
            };
            position_of(setting, &element)
        };
        Ok(sealed::Located {
            position,
            point: x,
            operations,
            translations,
        })
    }

    fn image(&self, op: &AffineOp<2>) -> Result<Self> {
        reduced_image(op, self)
    }
}

fn located<P: Point<2>>(
    setting: Setting<PlaneGroup>,
    point: P,
    tolerance: Tolerance<Points>,
) -> Result<sealed::Located<P, 2>> {
    point.locate(setting, tolerance)
}

fn site_symmetry<P: Point<2>>(
    setting: Setting<PlaneGroup>,
    located: sealed::Located<P, 2>,
) -> AffineSiteSymmetry<2, P> {
    AffineSiteSymmetry {
        point: located.point,
        multiplicity: setting.group().order() / located.operations.len(),
        general: located.operations.len() == 1,
        operations: located.operations,
        translations: located.translations,
    }
}

fn orbit<P: Point<2>>(
    setting: Setting<PlaneGroup>,
    located: &sealed::Located<P, 2>,
) -> Result<Vec<OrbitEntry<P>>> {
    let group = setting.group();
    let index = |i: usize| u16::try_from(i).expect("a plane group has at most 12 operations");
    let mut done = vec![false; group.order()];
    let mut entries = Vec::new();
    for (i, op) in group.elements().iter().enumerate() {
        if done[i] {
            continue;
        }
        // The left coset g·H of the site symmetry H: the operations that map the point where g
        // does.
        let mut coset = located
            .operations
            .iter()
            .map(|&h| group.product(index(i), index(h)).map(usize::from))
            .collect::<Result<Vec<usize>>>()?;
        coset.sort_unstable();
        coset.dedup();
        for &j in &coset {
            done[j] = true;
        }
        entries.push(OrbitEntry {
            image: located.point.image(op)?,
            operations: coset,
        });
    }
    Ok(entries)
}

impl Setting<PlaneGroup> {
    /// The site symmetry of a point: the operations that map it onto itself modulo the lattice,
    /// each with the lattice translation that makes it fix the point. An exact point is decided
    /// exactly; a point in floating point within the tolerance [`EPSILON`](crate::tolerances::EPSILON)
    /// ([`site_symmetry_with`](Self::site_symmetry_with)).
    ///
    /// ```
    /// use symcrys_next::catalogue::PlaneGroup;
    /// use symcrys_next::math::{Rational, Vector};
    ///
    /// let p4mm = PlaneGroup::P4mm.default_setting();
    /// let third = |n| Rational::new(n, 3).unwrap();
    /// let site = p4mm.site_symmetry(Vector::new([third(1), third(2)])).unwrap();
    /// // -y,-x maps 1/3,2/3 onto -2/3,-1/3, which the lattice translation (1, 1) brings back.
    /// assert_eq!(site.operations, [0, 7]);
    /// assert_eq!(site.translations[1], Vector::new([1, 1]));
    /// assert_eq!(site.multiplicity, 4);
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate in floating point that is not finite.
    pub fn site_symmetry<P: Point<2>>(self, point: P) -> Result<AffineSiteSymmetry<2, P>> {
        Ok(site_symmetry(
            self,
            located(self, point, Tolerance::default())?,
        ))
    }

    /// The site symmetry of a point in floating point, with its Wyckoff position decided within
    /// `tolerance`, per coordinate modulo the lattice: the point is set onto the most special
    /// position within the tolerance (the smallest multiplicity), of those of equal multiplicity
    /// the nearest, and its site symmetry is that of the point there. The distance to a position
    /// decides, not that of an image: a point 0.012 from the mirror line of `pm` lies on it at the
    /// tolerance 0.02, although its image is 0.024 away. Onto a rotation point the point is set to
    /// the nearest doubles of its coordinates; onto a line parallel to an axis its fixed coordinate
    /// is set so and the other kept; onto another line both coordinates move by the same amount.
    ///
    /// The point is first reduced into [0, 1)² and its distances are measured in floating point:
    /// a negative coordinate is rounded once by the reduction, and an element whose coordinates
    /// are not doubles (1/3) is measured from their nearest doubles, so that a tolerance below a
    /// few units of 2⁻⁵³ can miss an element the point lies on exactly. An exact point
    /// ([`site_symmetry`](Self::site_symmetry) with a [`Vector<Rational, 2>`]) is decided exactly.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate that is not finite.
    pub fn site_symmetry_with(
        self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<AffineSiteSymmetry<2, Vector<f64, 2>>> {
        Ok(site_symmetry(self, located(self, point, tolerance)?))
    }

    /// The orbit of a point: one entry per left coset g·H of its site symmetry H, in the order of
    /// the operations g, each with the image of the point in [0, 1)² and the operations of the
    /// coset, ascending; the first entry is the point. A point in floating point is set onto its
    /// Wyckoff position first, as [`site_symmetry`](Self::site_symmetry) sets it, within the
    /// tolerance [`EPSILON`](crate::tolerances::EPSILON).
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate in floating point that is not finite;
    /// [`Error::Overflow`] where an image of an exact point does not fit.
    pub fn orbit<P: Point<2>>(self, point: P) -> Result<Vec<OrbitEntry<P>>> {
        orbit(self, &located(self, point, Tolerance::default())?)
    }

    /// The orbit of a point in floating point, set onto its Wyckoff position within `tolerance`
    /// as [`site_symmetry_with`](Self::site_symmetry_with) sets it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate that is not finite.
    pub fn orbit_with(
        self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Vector<f64, 2>>>> {
        orbit(self, &located(self, point, tolerance)?)
    }

    /// The Wyckoff position of a point: for an exact point the one whose rotation points or mirror
    /// lines hold the element of its site symmetry, decided exactly; for a point in floating point
    /// the one it lies on within the tolerance [`EPSILON`](crate::tolerances::EPSILON), as
    /// [`site_symmetry`](Self::site_symmetry) decides it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate in floating point that is not finite.
    pub fn wyckoff_position<P: Point<2>>(
        self,
        point: P,
    ) -> Result<&'static AffineWyckoffPosition<2>> {
        let position = located(self, point, Tolerance::default())?.position;
        Ok(&self.wyckoff_positions()[position])
    }

    /// The Wyckoff position a point in floating point lies on within `tolerance`, as
    /// [`site_symmetry_with`](Self::site_symmetry_with) decides it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate that is not finite.
    pub fn wyckoff_position_with(
        self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<&'static AffineWyckoffPosition<2>> {
        let position = located(self, point, tolerance)?.position;
        Ok(&self.wyckoff_positions()[position])
    }
}

impl PlaneGroup {
    /// The oriented site-symmetry symbol of the origin of the conventional cell, that of its
    /// Wyckoff position (`4..` for `p4gm`, `1` for `pg`). ITA's line "Origin" names the elements
    /// through the origin instead ("at 4 1 g", "on g").
    ///
    /// # Panics
    ///
    /// Where the origin lies in no Wyckoff position, a fault of the crate.
    #[must_use]
    pub fn origin_site_symmetry(self) -> &'static str {
        self.default_setting()
            .wyckoff_position(Vector::new([Rational::ZERO; 2]))
            .expect("the origin has a Wyckoff position")
            .site_symmetry()
    }
}

#[cfg(test)]
mod tests;

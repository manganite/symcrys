//! Site symmetry and orbits under a caller's group of the plane ([`AffineGroup<2>`]): of points,
//! exact or in floating point, and of lattice directions and edges, by its linear parts.
//!
//! An exact point is decided exactly. A point in floating point is set onto the most special
//! symmetry element of the group within the tolerance (symcrys `docs/conventions.md`, "Plane
//! groups"), and every decision on the way is exact: the point is the binary fraction it is, the
//! elements (rotation points and mirror lines, the fixed sets of the operations) are exact, and
//! their distances are compared with the tolerance exactly, so that the answer holds for the
//! numbers given also where the matrices have large entries.

use super::plane::AffineSiteSymmetry;
use super::{Direction, OrbitEntry, SiteSymmetry};
use crate::analysis::elements::plane::Translations;
use crate::error::{Error, Result};
use crate::group::{AffineGroup, AffineLaw, Group};
use crate::lattice::{Hkl, Uvw};
use crate::math::exact::BigFraction;
use crate::math::wide::BigInt;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic, PointOp};
use crate::tolerances::{Points, Tolerance};
use std::cmp::Ordering;

const OPERATION: &str = "site symmetry and orbit under a caller's group";

fn overflow() -> Error {
    Error::Overflow {
        operation: OPERATION,
    }
}

pub(super) mod sealed {
    use super::super::OrbitEntry;
    use crate::error::Result;
    use crate::group::AffineGroup;
    use crate::tolerances::{Points, Tolerance};

    /// What a caller's group is asked of; not part of the public interface.
    pub trait Site<const N: usize>: Sized {
        /// The site symmetry of a site of this kind.
        type Symmetry;

        /// The site symmetry under the group, a point decided within the tolerance.
        fn site_symmetry_in(
            self,
            group: &AffineGroup<N>,
            tolerance: Tolerance<Points>,
        ) -> Result<Self::Symmetry>;

        /// The orbit under the group, a point set onto its element within the tolerance first.
        fn orbit_in(
            self,
            group: &AffineGroup<N>,
            tolerance: Tolerance<Points>,
        ) -> Result<Vec<OrbitEntry<Self>>>;
    }
}

/// What a caller's group ([`AffineGroup`]) acts on: a point ([`Point`](super::Point)), exact or
/// in floating point, whose site symmetry is an [`AffineSiteSymmetry`]; or a lattice direction
/// [`Uvw`] or an edge [`Hkl`], moved by the linear parts alone, whose site symmetry is a
/// [`SiteSymmetry`]. `N` is the dimension.
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Site<const N: usize>: sealed::Site<N> {}

impl sealed::Site<2> for Vector<Rational, 2> {
    type Symmetry = AffineSiteSymmetry<2, Self>;

    fn site_symmetry_in(
        self,
        group: &AffineGroup<2>,
        _tolerance: Tolerance<Points>,
    ) -> Result<Self::Symmetry> {
        let found = exactly(group, &self)?;
        Ok(symmetry(group, self.fract(), found))
    }

    fn orbit_in(
        self,
        group: &AffineGroup<2>,
        _: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
        let found = exactly(group, &self)?;
        orbit(group.group(), &found, Translations::Plane, |x| {
            Ok(Vector::new([
                x[0].to_rational(OPERATION)?,
                x[1].to_rational(OPERATION)?,
            ]))
        })
    }
}

impl sealed::Site<2> for Vector<f64, 2> {
    type Symmetry = AffineSiteSymmetry<2, Self>;

    fn site_symmetry_in(
        self,
        group: &AffineGroup<2>,
        tolerance: Tolerance<Points>,
    ) -> Result<Self::Symmetry> {
        let ops = group.reduced_operations();
        let found = place(ops, &self, tolerance, Translations::Plane)?;
        let written = located_f64(ops, found, Translations::Plane)?;
        Ok(AffineSiteSymmetry {
            point: written.point,
            multiplicity: ops.len() / written.operations.len(),
            general: written.operations.len() == 1,
            operations: written.operations,
            translations: written.translations,
        })
    }

    fn orbit_in(
        self,
        group: &AffineGroup<2>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
        let found = place(
            group.reduced_operations(),
            &self,
            tolerance,
            Translations::Plane,
        )?;
        orbit(group.group(), &found, Translations::Plane, |x| {
            Ok(to_f64(x, Translations::Plane))
        })
    }
}

impl Site<2> for Vector<Rational, 2> {}
impl Site<2> for Vector<f64, 2> {}

impl sealed::Site<2> for Uvw<2> {
    type Symmetry = SiteSymmetry;

    fn site_symmetry_in(
        self,
        group: &AffineGroup<2>,
        _: Tolerance<Points>,
    ) -> Result<SiteSymmetry> {
        direction_site_symmetry(group, self)
    }

    fn orbit_in(
        self,
        group: &AffineGroup<2>,
        _: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
        direction_orbit(group, self)
    }
}

impl sealed::Site<2> for Hkl<2> {
    type Symmetry = SiteSymmetry;

    fn site_symmetry_in(
        self,
        group: &AffineGroup<2>,
        _: Tolerance<Points>,
    ) -> Result<SiteSymmetry> {
        direction_site_symmetry(group, self)
    }

    fn orbit_in(
        self,
        group: &AffineGroup<2>,
        _: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Self>>> {
        direction_orbit(group, self)
    }
}

impl Site<2> for Uvw<2> {}
impl Site<2> for Hkl<2> {}

/// The linear part of an element as a point operation.
fn linear(op: &AffineOp<2>) -> PointOp<2> {
    PointOp::new(*op.linear_part(), (), NonMagnetic)
        .expect("an element of a group has a unimodular linear part")
}

fn direction_site_symmetry<D: Direction<2>>(
    group: &AffineGroup<2>,
    direction: D,
) -> Result<SiteSymmetry> {
    let direction = super::checked(direction)?;
    let elements = group.reduced_operations();
    let operations: Vec<usize> = (0..elements.len())
        .filter(|&i| direction.is_fixed_by(&linear(&elements[i])))
        .collect();
    Ok(SiteSymmetry {
        multiplicity: elements.len() / operations.len(),
        general: operations
            .iter()
            .all(|&i| *elements[i].linear_part() == Matrix::identity()),
        operations,
    })
}

fn direction_orbit<D: Direction<2>>(
    group: &AffineGroup<2>,
    direction: D,
) -> Result<Vec<OrbitEntry<D>>> {
    let direction = super::checked(direction)?;
    let mut entries: Vec<OrbitEntry<D>> = Vec::new();
    for (i, op) in group.reduced_operations().iter().enumerate() {
        let image = direction.image(&linear(op)).map_err(|_| overflow())?;
        match entries.iter_mut().find(|e| e.image == image) {
            Some(entry) => entry.operations.push(i),
            None => entries.push(OrbitEntry {
                image,
                operations: vec![i],
            }),
        }
    }
    Ok(entries)
}

/// A point located in a group: the point modulo the lattice (exact, or as written in floating
/// point), its site symmetry and the lattice translations that make each operation of it fix the
/// point.
pub(crate) struct Found<P = [BigFraction; 2]> {
    pub(crate) point: P,
    pub(crate) operations: Vec<usize>,
    pub(crate) translations: Vec<Vector<i64, 2>>,
}

fn symmetry<P>(group: &AffineGroup<2>, point: P, found: Found) -> AffineSiteSymmetry<2, P> {
    AffineSiteSymmetry {
        point,
        multiplicity: group.reduced_operations().len() / found.operations.len(),
        general: found.operations.len() == 1,
        operations: found.operations,
        translations: found.translations,
    }
}

/// A located point in floating point with the lattice translations of its site symmetry: a
/// periodic coordinate just below 1, which rounds to 1, is written 0, the representative one
/// lattice vector eᵢ lower, and each translation t of an operation (W, w) becomes t − (I − W)·eᵢ,
/// so that W·x + w + t = x holds for the point written.
///
/// # Errors
///
/// [`Error::Overflow`] where a translation does not fit.
pub(crate) fn located_f64(
    ops: &[AffineOp<2>],
    found: Found,
    lattice: Translations,
) -> Result<Found<Vector<f64, 2>>> {
    let rounded = found.point.clone().map(|c| c.to_f64());
    let wrapped: [bool; 2] = std::array::from_fn(|i| lattice.periodic(i) && rounded[i] >= 1.0);
    let point = Vector::new(std::array::from_fn(|i| {
        if wrapped[i] { 0.0 } else { rounded[i] }
    }));
    let mut translations = Vec::with_capacity(found.translations.len());
    for (&index, t) in found.operations.iter().zip(&found.translations) {
        let w = ops[index].linear_part().rows();
        let t = t.components();
        // t_k − Σᵢ (δ_ki − W_ki) over the wrapped i, in i128, so that only the result can overflow.
        let mut adjusted = [0_i64; 2];
        for (k, a) in adjusted.iter_mut().enumerate() {
            let sum = (0..2)
                .filter(|&i| wrapped[i])
                .fold(i128::from(t[k]), |s, i| {
                    s - i128::from(k == i) + i128::from(w[k][i])
                });
            *a = i64::try_from(sum).map_err(|_| overflow())?;
        }
        translations.push(Vector::new(adjusted));
    }
    Ok(Found {
        point,
        operations: found.operations,
        translations,
    })
}

/// The point in floating point, each coordinate correctly rounded; a periodic coordinate just
/// below 1, which rounds to 1, becomes 0.
pub(crate) fn to_f64(x: &[BigFraction; 2], translations: Translations) -> Vector<f64, 2> {
    Vector::new(std::array::from_fn(|i| {
        let v = x[i].to_f64();
        if translations.periodic(i) && v >= 1.0 {
            0.0
        } else {
            v
        }
    }))
}

/// The coordinate i modulo the lattice: in [0, 1) where it is periodic, else as it is.
pub(crate) fn reduced(x: BigFraction, i: usize, translations: Translations) -> BigFraction {
    if translations.periodic(i) {
        x.fract()
    } else {
        x
    }
}

/// Whether a difference of the coordinate i is one of a lattice translation: an integer where the
/// coordinate is periodic, else zero.
fn in_lattice(difference: &BigFraction, i: usize, translations: Translations) -> bool {
    if translations.periodic(i) {
        difference.is_integer()
    } else {
        difference.is_zero()
    }
}

fn integer(n: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(n))
}

fn wide(n: i128) -> BigFraction {
    BigFraction::integer(&BigInt::from_i128(n))
}

/// The lattice translation t with W·x + w + t = x; none where W·x + w − x is no lattice vector.
fn fixing(
    op: &AffineOp<2>,
    x: &[BigFraction; 2],
    translations: Translations,
) -> Result<Option<Vector<i64, 2>>> {
    let w = op.linear_part().rows();
    let shift = op.translation_part();
    let mut t = [0; 2];
    for i in 0..2 {
        let image = BigFraction::of(shift[i])
            .add(&integer(w[i][0]).mul(&x[0]))
            .add(&integer(w[i][1]).mul(&x[1]));
        let difference = x[i].sub(&image);
        if !in_lattice(&difference, i, translations) {
            return Ok(None);
        }
        t[i] = difference.to_i64().ok_or_else(overflow)?;
    }
    Ok(Some(Vector::new(t)))
}

/// The image W·x + w modulo the lattice.
fn image(op: &AffineOp<2>, x: &[BigFraction; 2], translations: Translations) -> [BigFraction; 2] {
    let w = op.linear_part().rows();
    let shift = op.translation_part();
    std::array::from_fn(|i| {
        let image = BigFraction::of(shift[i])
            .add(&integer(w[i][0]).mul(&x[0]))
            .add(&integer(w[i][1]).mul(&x[1]));
        reduced(image, i, translations)
    })
}

/// The site symmetry of an exact point: every element that fixes it modulo ℤ².
fn exactly(group: &AffineGroup<2>, x: &Vector<Rational, 2>) -> Result<Found> {
    exactly_at(
        group.reduced_operations(),
        x.fract().components().map(BigFraction::of),
        Translations::Plane,
    )
}

/// A symmetry element of the group modulo its lattice: a rotation point modulo the lattice, or the
/// mirror lines n·x = c + m·p, m ∈ ℤ, n a primitive row of integers, p the step of the lattice
/// for n ([`Translations::step`]), c in [0, p) or, where p is 0, any value.
pub(crate) enum Element {
    Point([BigFraction; 2]),
    Line {
        normal: [i128; 2],
        constant: BigFraction,
        step: i128,
    },
}

/// The mirror lines n·x = s with the step of the lattice, s reduced modulo it.
fn line(normal: [i128; 2], s: &BigFraction, translations: Translations) -> Element {
    let step = translations.step(normal);
    let constant = if step == 0 {
        s.clone()
    } else {
        let p = wide(step);
        s.div(&p).expect("the step is not zero").fract().mul(&p)
    };
    Element::Line {
        normal,
        constant,
        step,
    }
}

/// The greatest common divisor and Bézout's coefficients: (λ, u, v) with u·a + v·b = λ ≥ 0.
fn bezout(a: i128, b: i128) -> (i128, i128, i128) {
    let (mut r0, mut r1) = (a, b);
    let (mut s0, mut s1) = (1_i128, 0_i128);
    let (mut t0, mut t1) = (0_i128, 1_i128);
    while r1 != 0 {
        let q = r0.div_euclid(r1);
        (r0, r1) = (r1, r0 - q * r1);
        (s0, s1) = (s1, s0 - q * s1);
        (t0, t1) = (t1, t0 - q * t1);
    }
    if r0 < 0 {
        (-r0, -s0, -t0)
    } else {
        (r0, s0, t0)
    }
}

/// The elements of an operation (W, w) with W ≠ I modulo the lattice: the solutions of
/// (I − W)·x = w + t, t in the lattice. For a rotation I − W is invertible with
/// m = det(I − W) ∈ {1, 2, 3, 4}, and the points for t ∈ {0, …, m − 1}² are all of them modulo ℤ²,
/// m·ℤ² lying in (I − W)ℤ²; in ℤa those for t ∈ {0, …, m − 1} × {0}, the linear parts of a frieze
/// group being diagonal. For a reflection the rows of I − W are g·n and h·n for a primitive n. In
/// ℤ², with u·g + v·h = λ = gcd(g, h) the lines n·x = s have λ·s = u(w + t)ₖ + v(w + t)₁₋ₖ, so s
/// modulo 1 is among (u·wₖ + v·w₁₋ₖ + t)/λ, t = 0, …, λ − 1, kept where both rows hold. In ℤa see
/// [`frieze_lines`]. A glide reflection has none.
fn elements_of(op: &AffineOp<2>, translations: Translations) -> Vec<Element> {
    let [[a, b], [c, d]] = op.linear_part().rows().map(|r| r.map(i128::from));
    let m = [[1 - a, -b], [-c, 1 - d]];
    let w = op.translation_part().components().map(BigFraction::of);
    let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];
    if det != 0 {
        let size = det.abs();
        let along_b = if translations.periodic(1) { size } else { 1 };
        let mut points: Vec<[BigFraction; 2]> = Vec::new();
        for t0 in 0..size {
            for t1 in 0..along_b {
                let v = [w[0].add(&wide(t0)), w[1].add(&wide(t1))];
                let x = [
                    wide(m[1][1]).mul(&v[0]).sub(&wide(m[0][1]).mul(&v[1])),
                    wide(m[0][0]).mul(&v[1]).sub(&wide(m[1][0]).mul(&v[0])),
                ];
                let x: [BigFraction; 2] = std::array::from_fn(|i| {
                    let c = x[i].div(&wide(det)).expect("det is not zero");
                    reduced(c, i, translations)
                });
                if !points.iter().any(|p| same(p, &x)) {
                    points.push(x);
                }
            }
        }
        return points.into_iter().map(Element::Point).collect();
    }
    if translations == Translations::Frieze {
        return frieze_lines(m, &w);
    }
    let k = usize::from(m[0] == [0, 0]);
    let row = m[k];
    let g0 = bezout(row[0], row[1]).0;
    let mut n = [row[0] / g0, row[1] / g0];
    if n[0] < 0 || (n[0] == 0 && n[1] < 0) {
        n = [-n[0], -n[1]];
    }
    let scalar = |r: [i128; 2]| if n[0] == 0 { r[1] / n[1] } else { r[0] / n[0] };
    let (g, h) = (scalar(row), scalar(m[1 - k]));
    let (lambda, u, v) = bezout(g, h);
    let mut lines = Vec::new();
    for t in 0..lambda {
        let s = wide(u)
            .mul(&w[k])
            .add(&wide(v).mul(&w[1 - k]))
            .add(&wide(t))
            .div(&wide(lambda))
            .expect("λ is not zero");
        if wide(g).mul(&s).sub(&w[k]).is_integer() && wide(h).mul(&s).sub(&w[1 - k]).is_integer() {
            lines.push(line(n, &s, translations));
        }
    }
    lines
}

/// The mirror lines of a reflection (W, w) of a frieze group modulo ℤa: the solutions of (I − W)·x
/// = w + (t, 0), t ∈ ℤ. The linear part being diagonal, the rows of I − W are c₀·n and c₁·n for n =
/// (1, 0) or (0, 1), one of c₀, c₁ zero. With c₁ ≠ 0 the line is y = w₁/c₁, kept where the first
/// row holds, w₀ being an integer then; with c₀ ≠ 0 the lines are x = (w₀ + t)/c₀, modulo 1 those
/// for t = 0, …, |c₀| − 1, kept where w₁ is 0; a glide reflection has none.
fn frieze_lines(m: [[i128; 2]; 2], w: &[BigFraction; 2]) -> Vec<Element> {
    let diagonal = "the linear part of a frieze group is diagonal";
    assert!(m[0][1] == 0 && m[1][0] == 0, "{diagonal}");
    let (c0, c1) = (m[0][0], m[1][1]);
    if c1 != 0 {
        let s = w[1].div(&wide(c1)).expect("c₁ is not zero");
        let holds = wide(c0).mul(&s).sub(&w[0]).is_integer();
        return if holds {
            vec![line([0, 1], &s, Translations::Frieze)]
        } else {
            Vec::new()
        };
    }
    if !w[1].is_zero() {
        return Vec::new();
    }
    // The values (w₀ + t)/c₀ for t < |c₀| differ by less than 1: distinct modulo 1.
    (0..c0.abs())
        .map(|t| {
            let s = w[0].add(&wide(t)).div(&wide(c0)).expect("c₀ is not zero");
            line([1, 0], &s, Translations::Frieze)
        })
        .collect()
}

fn same(a: &[BigFraction; 2], b: &[BigFraction; 2]) -> bool {
    a[0].cmp_value(&b[0]) == Ordering::Equal && a[1].cmp_value(&b[1]) == Ordering::Equal
}

/// The integers nearest to x: one, or both where x lies halfway between two.
pub(crate) fn nearest_integers(x: &BigFraction) -> Vec<BigInt> {
    let floor = x.floor_quotient(1);
    let f = x.sub(&BigFraction::integer(&floor));
    let half = BigFraction::of(Rational::new(1, 2).expect("1/2"));
    match f.cmp_value(&half) {
        Ordering::Less => vec![floor],
        Ordering::Greater => vec![floor.add(&BigInt::from_i64(1))],
        Ordering::Equal => vec![floor.clone(), floor.add(&BigInt::from_i64(1))],
    }
}

/// The points per coordinate of the lines n·x = c + m·p nearest to q, with their distance
/// |n·q − c − m·p|/‖n‖₁: onto a line along an axis the point with the other coordinate of q, onto
/// another line q moved by the same amount along both axes; both translates where two are equally
/// near. The step p is that of the lattice for n ([`Translations::step`]): 1 in ℤ², |n₀| in ℤa,
/// and 0 for a line without translates. The points are not reduced modulo the lattice.
pub(crate) fn onto_lines(
    normal: [i128; 2],
    constant: &BigFraction,
    step: i128,
    q: &[BigFraction; 2],
) -> Vec<([BigFraction; 2], BigFraction)> {
    let nq = wide(normal[0]).mul(&q[0]).add(&wide(normal[1]).mul(&q[1]));
    let norm = wide(normal[0].abs() + normal[1].abs());
    let translates = if step == 0 {
        vec![integer(0)]
    } else {
        let p = wide(step);
        nearest_integers(&nq.sub(constant).div(&p).expect("the step is not zero"))
            .into_iter()
            .map(|m| BigFraction::integer(&m).mul(&p))
            .collect()
    };
    translates
        .into_iter()
        .map(|shift| {
            let target = constant.add(&shift);
            let s = nq.sub(&target).div(&norm).expect("n is not zero");
            let on = if normal[1] == 0 {
                [target.div(&wide(normal[0])).expect("n₀ ≠ 0"), q[1].clone()]
            } else if normal[0] == 0 {
                [q[0].clone(), target.div(&wide(normal[1])).expect("n₁ ≠ 0")]
            } else {
                let step = |k: usize| {
                    if normal[k] > 0 {
                        s.clone()
                    } else {
                        integer(0).sub(&s)
                    }
                };
                [q[0].sub(&step(0)), q[1].sub(&step(1))]
            };
            (on, s.abs())
        })
        .collect()
}

/// The distance per coordinate of q to the nearest lattice translates of an element, and the
/// points of them the point is set onto, modulo the lattice: a rotation point itself; on a line
/// the points of [`onto_lines`], both where two translates are equally near. Along a periodic
/// coordinate the distance is that to the nearest translate, along another the plain one.
pub(crate) fn distance(
    element: &Element,
    q: &[BigFraction; 2],
    translations: Translations,
) -> Vec<([BigFraction; 2], BigFraction)> {
    match element {
        Element::Point(x) => {
            let along = |i: usize| {
                let d = q[i].sub(&x[i]);
                if translations.periodic(i) {
                    d.distance_to_integer()
                } else {
                    d.abs()
                }
            };
            let (d0, d1) = (along(0), along(1));
            let d = if d0.cmp_value(&d1) == Ordering::Less {
                d1
            } else {
                d0
            };
            vec![(x.clone(), d)]
        }
        Element::Line {
            normal,
            constant,
            step,
        } => onto_lines(*normal, constant, *step, q)
            .into_iter()
            .map(|(on, d)| {
                let [x, y] = on;
                (
                    [reduced(x, 0, translations), reduced(y, 1, translations)],
                    d,
                )
            })
            .collect(),
    }
}

/// Whether the element (W, w) maps x onto itself modulo the lattice.
fn fixes(op: &AffineOp<2>, x: &[BigFraction; 2], translations: Translations) -> bool {
    let w = op.linear_part().rows();
    let shift = op.translation_part();
    (0..2).all(|i| {
        let image = BigFraction::of(shift[i])
            .add(&integer(w[i][0]).mul(&x[0]))
            .add(&integer(w[i][1]).mul(&x[1]));
        in_lattice(&x[i].sub(&image), i, translations)
    })
}

/// The site symmetry of a point in floating point under the elements `ops` of a group modulo its
/// lattice, ℤ² or ℤa (symcrys `docs/conventions.md`, "Plane groups"; for the frieze groups the
/// convention of this crate, `GUIDE.md` §2): of the symmetry elements of the operations whose
/// distance to the point, per coordinate modulo the lattice (along a coordinate that is not
/// periodic the plain distance), is below the tolerance, the one fixed by the most operations, of
/// those fixed by equally many the nearest; the plane, fixed by the identity, always qualifies. Of
/// candidates equally near, the one whose point the given one is set onto, modulo the lattice, is
/// least, by x, then by y: a rule of the points alone, so that the answer does not depend on the
/// order of the operations. The lattice translations are computed for the candidate chosen only.
///
/// # Errors
///
/// [`Error::NotFinite`] for a coordinate that is not finite; [`Error::Overflow`] where a lattice
/// translation of the site symmetry chosen does not fit.
pub(crate) fn place(
    ops: &[AffineOp<2>],
    p: &Vector<f64, 2>,
    tolerance: Tolerance<Points>,
    translations: Translations,
) -> Result<Found> {
    if !p.components().iter().all(|x| x.is_finite()) {
        return Err(Error::NotFinite {
            operation: OPERATION,
        });
    }
    let q: [BigFraction; 2] =
        std::array::from_fn(|i| reduced(BigFraction::from_f64(p[i]), i, translations));
    let bound = BigFraction::from_f64(tolerance.value());
    // Candidates: the number of operations that fix them, the distance and the point set onto
    // them; the plane, at distance 0, fixed pointwise by the identity alone, first.
    let mut candidates: Vec<(usize, BigFraction, [BigFraction; 2])> =
        vec![(1, integer(0), q.clone())];
    for op in ops {
        if *op.linear_part() == Matrix::identity() {
            continue;
        }
        for element in elements_of(op, translations) {
            for (on, d) in distance(&element, &q, translations) {
                if d.cmp_value(&bound) != Ordering::Less {
                    continue;
                }
                // The operations that fix the point set onto a line are those that fix the line,
                // unless the point is a rotation point; then that point is a candidate of its own,
                // at most as far, with the same operations, and the choice is the same.
                let count = ops.iter().filter(|op| fixes(op, &on, translations)).count();
                candidates.push((count, d, on));
            }
        }
    }
    let most = candidates
        .iter()
        .map(|c| c.0)
        .max()
        .expect("the plane is a candidate");
    let nearest = candidates
        .iter()
        .filter(|c| c.0 == most)
        .map(|c| &c.1)
        .min_by(|a, b| a.cmp_value(b))
        .expect("a candidate has the most operations")
        .clone();
    let least = |a: &[BigFraction; 2], b: &[BigFraction; 2]| {
        a[0].cmp_value(&b[0]).then_with(|| a[1].cmp_value(&b[1]))
    };
    let (count, _, on) = candidates
        .into_iter()
        .filter(|c| c.0 == most && c.1.cmp_value(&nearest) == Ordering::Equal)
        .min_by(|a, b| least(&a.2, &b.2))
        .expect("a candidate is the best");
    if count == 1 {
        let identity = ops
            .iter()
            .position(|op| *op == AffineOp::identity())
            .expect("a group holds the identity");
        return Ok(Found {
            point: on,
            operations: vec![identity],
            translations: vec![Vector::zero()],
        });
    }
    exactly_at(ops, on, translations)
}

/// The site symmetry of an exact point modulo the lattice.
pub(crate) fn exactly_at(
    ops: &[AffineOp<2>],
    point: [BigFraction; 2],
    lattice: Translations,
) -> Result<Found> {
    let mut operations = Vec::new();
    let mut translations = Vec::new();
    for (i, op) in ops.iter().enumerate() {
        if let Some(t) = fixing(op, &point, lattice)? {
            operations.push(i);
            translations.push(t);
        }
    }
    Ok(Found {
        point,
        operations,
        translations,
    })
}

/// The orbit of a located point: one entry per left coset g·H of its site symmetry H, in the
/// order of the elements g, with the image of the point, exact, converted by `convert`.
pub(crate) fn orbit<P>(
    g: &Group<AffineLaw<2, NonMagnetic>>,
    found: &Found,
    translations: Translations,
    convert: impl Fn(&[BigFraction; 2]) -> Result<P>,
) -> Result<Vec<OrbitEntry<P>>> {
    let index = |i: usize| u16::try_from(i).expect("a caller's group has at most 240 elements");
    let mut done = vec![false; g.order()];
    let mut entries = Vec::new();
    for (i, op) in g.elements().iter().enumerate() {
        if done[i] {
            continue;
        }
        let mut coset = found
            .operations
            .iter()
            .map(|&h| g.product(index(i), index(h)).map(usize::from))
            .collect::<Result<Vec<usize>>>()?;
        coset.sort_unstable();
        coset.dedup();
        for &j in &coset {
            done[j] = true;
        }
        entries.push(OrbitEntry {
            image: convert(&image(op, &found.point, translations))?,
            operations: coset,
        });
    }
    Ok(entries)
}

impl AffineGroup<2> {
    /// The site symmetry of a point, a lattice direction or an edge ([`Site`]), with indices into
    /// [`reduced_operations`](Self::reduced_operations).
    ///
    /// - An exact point ([`Vector<Rational, 2>`]): the elements that map it onto itself modulo
    ///   ℤ², each with the lattice translation that makes it fix the point, decided exactly.
    /// - A point in floating point ([`Vector<f64, 2>`]): set onto the most special symmetry element
    ///   of the group (a rotation point or a mirror line, the fixed set of an element) whose
    ///   distance to it, per coordinate modulo the lattice, is below the tolerance
    ///   [`EPSILON`](crate::tolerances::EPSILON)
    ///   ([`site_symmetry_with`](Self::site_symmetry_with)), the site symmetry being that of the
    ///   point there. Of elements fixed by equally many operations the nearest, and where equally
    ///   near the one whose point the given one is set onto is least, by x, then by y. Every
    ///   decision is exact for the numbers given, as for a setting of a plane group
    ///   ([`Setting::site_symmetry_with`](crate::catalogue::Setting::site_symmetry_with)).
    /// - A lattice direction `[uv]` or an edge (hk): the elements whose linear part maps it onto
    ///   itself, exactly. Its multiplicity is the number of distinct images.
    ///
    /// ```
    /// use symcrys_next::{AffineGroup, AffineOp, Matrix, NonMagnetic, Rational, Uvw, Vector};
    ///
    /// // pm: x,y and -x,y, the mirror lines x = 0 and x = 1/2.
    /// let mirror = AffineOp::new(Matrix::new([[-1, 0], [0, 1]]), Vector::zero(), NonMagnetic)?;
    /// let group = AffineGroup::new(&[mirror])?;
    /// let half = Rational::new(1, 2)?;
    /// let site = group.site_symmetry(Vector::new([half, Rational::ZERO]))?;
    /// assert_eq!(site.operations, [0, 1]);
    /// assert_eq!(site.translations[1], Vector::new([1, 0]));
    /// // A point 10⁻⁶ from the line x = 0 lies on it at the default tolerance.
    /// let near = group.site_symmetry(Vector::new([1e-6, 0.3]))?;
    /// assert_eq!((near.point, near.multiplicity), (Vector::new([0.0, 0.3]), 1));
    /// assert_eq!(group.site_symmetry(Uvw([0, 1]))?.operations, [0, 1]);
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate in floating point that is not finite;
    /// [`Error::ZeroVector`] for the direction or edge zero; [`Error::Overflow`] for a component
    /// `i64::MIN` of a direction or an edge, and where a lattice translation of the site symmetry
    /// does not fit.
    pub fn site_symmetry<S: Site<2>>(&self, site: S) -> Result<S::Symmetry> {
        site.site_symmetry_in(self, Tolerance::default())
    }

    /// The site symmetry of a point in floating point within `tolerance`, as
    /// [`site_symmetry`](Self::site_symmetry) decides it.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry).
    pub fn site_symmetry_with(
        &self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<AffineSiteSymmetry<2, Vector<f64, 2>>> {
        sealed::Site::site_symmetry_in(point, self, tolerance)
    }

    /// The orbit of a point, a lattice direction or an edge ([`Site`]), with indices into
    /// [`reduced_operations`](Self::reduced_operations). Of a point: one entry per left coset g·H
    /// of its site symmetry H, in the order of the elements g, each with the image in [0, 1)² of
    /// the point (set onto its element first, for a point in floating point, as
    /// [`site_symmetry`](Self::site_symmetry) sets it) and the elements of the coset; the images
    /// are exact, converted to `f64` only at the end. Of a direction or an edge: its distinct
    /// images under the linear parts, in the order in which the elements reach them.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry); [`Error::Overflow`] where an image does not fit.
    pub fn orbit<S: Site<2>>(&self, site: S) -> Result<Vec<OrbitEntry<S>>> {
        site.orbit_in(self, Tolerance::default())
    }

    /// The orbit of a point in floating point, set onto its element within `tolerance`.
    ///
    /// # Errors
    ///
    /// As [`orbit`](Self::orbit).
    pub fn orbit_with(
        &self,
        point: Vector<f64, 2>,
        tolerance: Tolerance<Points>,
    ) -> Result<Vec<OrbitEntry<Vector<f64, 2>>>> {
        sealed::Site::orbit_in(point, self, tolerance)
    }
}

#[cfg(test)]
mod tests;

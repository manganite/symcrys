//! Asymmetric units and symmetry elements (rotation points, mirror/glide lines) of plane groups.

use std::fmt;
use std::sync::OnceLock;

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::integers::checked_add;
use crate::plane::affine::{ExactOperation2, IntVec2, Vec2, checked_mul2, mod1_rat};
use crate::plane::describe::{LatticeAxis, describe_plane_operation_raw};
use crate::plane::group_data::{
    Inequality, centring_translations_rational, plane_group_entry, plane_group_operations,
};
use crate::plane::keys::PlaneGroupKey;
use crate::rational::Rational;
use crate::tolerances::BOUNDARY_EPSILON;

const MAX_ELEMENTS: usize = 1_000_000;

/// Asymmetric unit of a plane group: ITA's inequalities and the convex polygon they bound.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AsymmetricUnit {
    /// ITA inequalities `[a, b, c]` representing `a*x + b*y <= c` in ITA's printed order.
    pub inequalities: Vec<Inequality>,
    /// Polygon vertices counter-clockwise (`a` towards `b`), starting from smallest `y`, then `x`.
    pub vertices: Vec<Vec2>,
    /// Index into `inequalities` holding edge `i` (from vertex `i` to `(i + 1) mod len`).
    pub edges: Vec<usize>,
}

/// Kind of symmetry line (`mirror` or `glide`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum SymmetryLineKind {
    /// Pure mirror line.
    Mirror,
    /// Glide line.
    Glide,
}

impl SymmetryLineKind {
    /// String form (`"mirror"` or `"glide"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mirror => "mirror",
            Self::Glide => "glide",
        }
    }
}

impl fmt::Display for SymmetryLineKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A rotation point in the plane (ITA Table 2.1.2.1, p. 145).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RotationPoint {
    /// Highest rotation order `n` (`2, 3, 4, 6`) about this point.
    pub n: u8,
    /// Coordinates `[x, y]` in the lattice basis.
    pub point: Vec2,
}

/// A mirror or glide line in the plane.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SymmetryLine {
    /// `'mirror'` or `'glide'`.
    pub kind: SymmetryLineKind,
    /// Shortest integer direction of the line, positive first non-zero component.
    pub direction: IntVec2,
    /// Normal of the line in the lattice basis.
    pub axis: LatticeAxis,
    /// Glide vector `s * direction` (`[0.0, 0.0]` for a mirror line).
    pub glide: Vec2,
    /// Point on the line (`y = 0`, or `x = 0` for a line along `a`).
    pub point: Vec2,
}

/// Symmetry elements (rotation points and mirror/glide lines) of a plane group.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SymmetryElements {
    /// Rotation points sorted by descending `n`, then `y`, then `x`.
    pub rotation_points: Vec<RotationPoint>,
    /// Mirror and glide lines sorted by direction, line offset coordinate, then mirror before glide.
    pub lines: Vec<SymmetryLine>,
}

/// Options for [`crate::plane::symmetry_elements_with`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SymmetryElementsOptions {
    /// Optional bounding box `[[x0, y0], [x1, y1]]` in lattice coordinates (`x0 <= x1`, `y0 <= y1`).
    #[cfg_attr(feature = "serde", serde(rename = "box"))]
    pub bounds: Option<[Vec2; 2]>,
}

impl SymmetryElementsOptions {
    /// Creates default options (`box = None`: elements modulo the lattice).
    #[must_use]
    pub const fn new() -> Self {
        Self { bounds: None }
    }

    /// Restricts/expands symmetry elements to all lattice translates meeting `bounds = [[x0, y0], [x1, y1]]`.
    #[must_use]
    pub const fn with_box(mut self, bounds: [Vec2; 2]) -> Self {
        self.bounds = Some(bounds);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ExactRotationPoint {
    pub n: u8,
    pub point: [Rational; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LineClass {
    pub kind: SymmetryLineKind,
    pub direction: IntVec2,
    pub axis: IntVec2,
    pub s: Rational,
    pub c: Rational,
    pub step: Rational,
}

#[derive(Debug, Clone)]
pub(crate) struct ElementClasses {
    pub rotations: Vec<ExactRotationPoint>,
    pub lines: Vec<LineClass>,
}

fn excess(q: Inequality, p: [Rational; 2]) -> Rational {
    let qx = Rational::from_int(q[0])
        .checked_mul(p[0])
        .expect("mul fits");
    let qy = Rational::from_int(q[1])
        .checked_mul(p[1])
        .expect("mul fits");
    qx.checked_add(qy)
        .expect("add fits")
        .checked_sub(Rational::from_int(q[2]))
        .expect("sub fits")
}

fn cross2(u: i64, v: i64, x: i64, y: i64) -> i64 {
    let p0 = checked_mul2(u, v, "polygon").expect("mul fits");
    let p1 = checked_mul2(x, y, "polygon").expect("mul fits");
    checked_add(p0, -p1, "polygon", "cross").expect("cross fits")
}

fn polygon(inequalities: &[Inequality]) -> Vec<[Rational; 2]> {
    let mut points: Vec<[Rational; 2]> = Vec::new();
    for i in 0..inequalities.len() {
        for j in (i + 1)..inequalities.len() {
            let [a1, b1, c1] = inequalities[i];
            let [a2, b2, c2] = inequalities[j];
            let det = cross2(a1, b2, a2, b1);
            if det == 0 {
                continue;
            }
            let px = Rational::new(cross2(c1, b2, c2, b1), det).expect("valid rational");
            let py = Rational::new(cross2(a1, c2, a2, c1), det).expect("valid rational");
            let p = [px, py];
            if inequalities.iter().all(|&q| excess(q, p).num() <= 0) && !points.contains(&p) {
                points.push(p);
            }
        }
    }
    assert!(points.len() >= 3, "asymmetric unit must be a polygon");
    #[allow(clippy::cast_precision_loss)]
    let n_f64 = points.len() as f64;
    let cx = points.iter().map(|p| p[0].to_f64()).sum::<f64>() / n_f64;
    let cy = points.iter().map(|p| p[1].to_f64()).sum::<f64>() / n_f64;
    points.sort_by(|p, q| {
        let ap = (p[1].to_f64() - cy).atan2(p[0].to_f64() - cx);
        let aq = (q[1].to_f64() - cy).atan2(q[0].to_f64() - cx);
        ap.total_cmp(&aq)
    });
    let mut lowest = 0_usize;
    for i in 1..points.len() {
        let p = points[i];
        let q = points[lowest];
        let dy = p[1].checked_sub(q[1]).expect("sub fits");
        let dx = p[0].checked_sub(q[0]).expect("sub fits");
        if dy.num() < 0 || (dy.is_zero() && dx.num() < 0) {
            lowest = i;
        }
    }
    points.rotate_left(lowest);
    points
}

static UNIT_CACHE: [OnceLock<AsymmetricUnit>; 17] = [
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
];

fn build_asymmetric_unit(key: PlaneGroupKey) -> AsymmetricUnit {
    let entry = plane_group_entry(key);
    let inequalities = entry.asymmetric_unit.to_vec();
    let vertices_rat = polygon(&inequalities);
    let edges = (0..vertices_rat.len())
        .map(|i| {
            let p = vertices_rat[i];
            let q = vertices_rat[(i + 1) % vertices_rat.len()];
            inequalities
                .iter()
                .position(|&e| excess(e, p).is_zero() && excess(e, q).is_zero())
                .expect("every polygon edge lies on an inequality")
        })
        .collect();
    let vertices = vertices_rat
        .into_iter()
        .map(|v| [v[0].to_f64(), v[1].to_f64()])
        .collect();
    AsymmetricUnit {
        inequalities,
        vertices,
        edges,
    }
}

/// Returns the asymmetric unit (ITA inequalities and convex polygon) of plane group `key`.
#[must_use]
pub fn asymmetric_unit(key: PlaneGroupKey) -> AsymmetricUnit {
    UNIT_CACHE[key.number() - 1]
        .get_or_init(|| build_asymmetric_unit(key))
        .clone()
}

pub(crate) fn line_point(d: IntVec2, c: Rational) -> [Rational; 2] {
    if d[1] != 0 {
        let px = c
            .checked_neg()
            .expect("neg fits")
            .checked_mul(Rational::new(1, d[1]).expect("d1 nonzero"))
            .expect("mul fits");
        [px, Rational::ZERO]
    } else {
        let py = c
            .checked_mul(Rational::new(1, d[0]).expect("d0 nonzero"))
            .expect("mul fits");
        [Rational::ZERO, py]
    }
}

fn line_parameter(l: &LineClass) -> f64 {
    let p = line_point(l.direction, l.c);
    if l.direction[1] != 0 {
        p[0].to_f64()
    } else {
        p[1].to_f64()
    }
}

#[allow(clippy::cast_possible_truncation)]
fn modulo_rat(v: Rational, m: Rational) -> Rational {
    let q = (v.to_f64() / m.to_f64() + BOUNDARY_EPSILON).floor() as i64;
    v.checked_sub(Rational::from_int(q).checked_mul(m).expect("mul fits"))
        .expect("sub fits")
}

fn class_offset(d: IntVec2, c: Rational, step: Rational) -> Rational {
    let reduced = modulo_rat(c, step);
    if d[1] == 0 {
        return reduced;
    }
    let x = Rational::new(-reduced.num(), reduced.den() * d[1]).expect("valid x");
    let shifted = modulo_rat(
        x,
        Rational::new(step.num(), step.den() * d[1].abs()).expect("valid step"),
    );
    Rational::new(-shifted.num() * d[1], shifted.den()).expect("valid offset")
}

fn line_step(d: IntVec2, taus: &[[Rational; 2]]) -> Rational {
    let mut step = Rational::ONE;
    for tau in taus {
        let shift = mod1_rat(
            Rational::from_int(-d[1])
                .checked_mul(tau[0])
                .expect("mul fits")
                .checked_add(
                    Rational::from_int(d[0])
                        .checked_mul(tau[1])
                        .expect("mul fits"),
                )
                .expect("add fits"),
        );
        if !shift.is_zero() && shift.to_f64() < step.to_f64() {
            step = shift;
        }
    }
    step
}

fn class_point(p: [Rational; 2], taus: &[[Rational; 2]]) -> [Rational; 2] {
    let mut best = p;
    for tau in taus {
        let q = [
            mod1_rat(p[0].checked_add(tau[0]).expect("add fits")),
            mod1_rat(p[1].checked_add(tau[1]).expect("add fits")),
        ];
        let dy = q[1].checked_sub(best[1]).expect("sub fits");
        let dx = q[0].checked_sub(best[0]).expect("sub fits");
        if dy.num() < 0 || (dy.is_zero() && dx.num() < 0) {
            best = q;
        }
    }
    best
}

static CLASS_CACHE: [OnceLock<ElementClasses>; 17] = [
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
];

pub(crate) fn element_classes(key: PlaneGroupKey) -> &'static ElementClasses {
    CLASS_CACHE[key.number() - 1].get_or_init(|| {
        let entry = plane_group_entry(key);
        let taus = centring_translations_rational(entry);
        let mut rotations: Vec<ExactRotationPoint> = Vec::new();
        let mut lines: Vec<LineClass> = Vec::new();

        for &op in plane_group_operations(key) {
            for ti in -3_i64..=3 {
                for tj in -3_i64..=3 {
                    let shifted = ExactOperation2 {
                        matrix: op.matrix,
                        translation: [
                            op.translation[0]
                                .checked_add(Rational::from_int(ti))
                                .expect("add fits"),
                            op.translation[1]
                                .checked_add(Rational::from_int(tj))
                                .expect("add fits"),
                        ],
                    };
                    let d = describe_plane_operation_raw(shifted).expect("valid group op");
                    match d.kind {
                        crate::plane::describe::PlaneOperationKind::Rotation => {
                            let loc = d.location.expect("rotation has location");
                            if !loc.iter().all(|v| v.num() >= 0 && v.num() <= v.den()) {
                                continue;
                            }
                            let p = class_point([mod1_rat(loc[0]), mod1_rat(loc[1])], &taus);
                            if let Some(known) = rotations.iter_mut().find(|r| r.point == p) {
                                known.n = known.n.max(d.n);
                            } else {
                                rotations.push(ExactRotationPoint { n: d.n, point: p });
                            }
                        }
                        crate::plane::describe::PlaneOperationKind::Reflection
                        | crate::plane::describe::PlaneOperationKind::GlideReflection => {
                            let dir = d.direction.expect("line has direction");
                            let p = d.location.expect("line has location");
                            let g = d.glide.unwrap_or([Rational::ZERO, Rational::ZERO]);
                            let s_raw = if dir[0] != 0 {
                                Rational::new(g[0].num(), g[0].den() * dir[0]).expect("valid s")
                            } else {
                                Rational::new(g[1].num(), g[1].den() * dir[1]).expect("valid s")
                            };
                            let s = mod1_rat(s_raw);
                            let step = line_step(dir, &taus);
                            let c_raw = Rational::from_int(-dir[1])
                                .checked_mul(p[0])
                                .expect("mul fits")
                                .checked_add(
                                    Rational::from_int(dir[0])
                                        .checked_mul(p[1])
                                        .expect("mul fits"),
                                )
                                .expect("add fits");
                            let c = class_offset(dir, c_raw, step);
                            if !lines
                                .iter()
                                .any(|l| l.direction == dir && l.c == c && l.s == s)
                            {
                                lines.push(LineClass {
                                    kind: if s.is_zero() {
                                        SymmetryLineKind::Mirror
                                    } else {
                                        SymmetryLineKind::Glide
                                    },
                                    direction: dir,
                                    axis: d.axis.expect("line has axis"),
                                    s,
                                    c,
                                    step,
                                });
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        ElementClasses { rotations, lines }
    })
}

fn finalize_elements(
    mut rotations: Vec<ExactRotationPoint>,
    mut lines: Vec<LineClass>,
) -> SymmetryElements {
    rotations.sort_by(|a, b| {
        b.n.cmp(&a.n)
            .then_with(|| a.point[1].to_f64().total_cmp(&b.point[1].to_f64()))
            .then_with(|| a.point[0].to_f64().total_cmp(&b.point[0].to_f64()))
    });
    lines.sort_by(|a, b| {
        a.direction[0]
            .cmp(&b.direction[0])
            .then_with(|| a.direction[1].cmp(&b.direction[1]))
            .then_with(|| line_parameter(a).total_cmp(&line_parameter(b)))
            .then_with(|| a.s.to_f64().total_cmp(&b.s.to_f64()))
    });

    SymmetryElements {
        rotation_points: rotations
            .into_iter()
            .map(|r| RotationPoint {
                n: r.n,
                point: [r.point[0].to_f64(), r.point[1].to_f64()],
            })
            .collect(),
        lines: lines
            .into_iter()
            .map(|l| {
                let g0 = Rational::from_int(l.direction[0])
                    .checked_mul(l.s)
                    .expect("mul fits")
                    .to_f64();
                let g1 = Rational::from_int(l.direction[1])
                    .checked_mul(l.s)
                    .expect("mul fits")
                    .to_f64();
                let pt = line_point(l.direction, l.c);
                SymmetryLine {
                    kind: l.kind,
                    direction: l.direction,
                    axis: LatticeAxis { lattice: l.axis },
                    glide: [g0, g1],
                    point: [pt[0].to_f64(), pt[1].to_f64()],
                }
            })
            .collect(),
    }
}

static ELEMENT_CACHE: [OnceLock<SymmetryElements>; 17] = [
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
];

/// Returns all symmetry elements of `key` modulo the lattice translations (centring included).
#[must_use]
pub fn symmetry_elements(key: PlaneGroupKey) -> SymmetryElements {
    ELEMENT_CACHE[key.number() - 1]
        .get_or_init(|| {
            let classes = element_classes(key);
            finalize_elements(classes.rotations.clone(), classes.lines.clone())
        })
        .clone()
}

#[allow(clippy::cast_precision_loss)]
fn line_box_range(direction: IntVec2, box_bounds: [Vec2; 2]) -> (f64, f64) {
    let [[x0, y0], [x1, y1]] = box_bounds;
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for x in [x0, x1] {
        for y in [y0, y1] {
            let v = -(direction[1] as f64) * x + (direction[0] as f64) * y;
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    (lo, hi)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
fn plane_elements_in_box(key: PlaneGroupKey, box_bounds: [Vec2; 2]) -> Result<SymmetryElements> {
    let [[x0, y0], [x1, y1]] = box_bounds;
    if !([x0, y0, x1, y1].iter().all(|v| v.is_finite()) && x0 <= x1 && y0 <= y1) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "A box must be [[x0, y0], [x1, y1]] with finite x0 <= x1 and y0 <= y1, not {box_bounds:?}"
            ),
        ));
    }

    let entry = plane_group_entry(key);
    let classes = element_classes(key);
    let mut taus = vec![[Rational::ZERO, Rational::ZERO]];
    taus.extend(centring_translations_rational(entry));

    let estimate =
        (classes.rotations.len() * taus.len()) as f64 * (x1 - x0 + 2.0) * (y1 - y0 + 2.0);
    if estimate > MAX_ELEMENTS as f64 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "The box holds about {:.0} rotation points, more than {MAX_ELEMENTS}",
                estimate.round()
            ),
        ));
    }

    let line_count: f64 = classes
        .lines
        .iter()
        .map(|l| {
            let (lo, hi) = line_box_range(l.direction, box_bounds);
            (hi - lo) / l.step.to_f64() + 1.0
        })
        .sum();
    if line_count > MAX_ELEMENTS as f64 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "The box meets about {:.0} lines, more than {MAX_ELEMENTS}",
                line_count.round()
            ),
        ));
    }

    let mut inside: Vec<ExactRotationPoint> = Vec::new();
    for rot in &classes.rotations {
        for tau in &taus {
            let bx = rot.point[0].checked_add(tau[0])?;
            let by = rot.point[1].checked_add(tau[1])?;
            let px = bx.to_f64();
            let py = by.to_f64();
            let i_min = (x0 - px - BOUNDARY_EPSILON).ceil() as i64;
            let i_max = (x1 - px + BOUNDARY_EPSILON).floor() as i64;
            let j_min = (y0 - py - BOUNDARY_EPSILON).ceil() as i64;
            let j_max = (y1 - py + BOUNDARY_EPSILON).floor() as i64;
            for i in i_min..=i_max {
                for j in j_min..=j_max {
                    let p = [
                        bx.checked_add(Rational::from_int(i))?,
                        by.checked_add(Rational::from_int(j))?,
                    ];
                    let qx = p[0].to_f64();
                    let qy = p[1].to_f64();
                    if qx >= x0 - BOUNDARY_EPSILON
                        && qx <= x1 + BOUNDARY_EPSILON
                        && qy >= y0 - BOUNDARY_EPSILON
                        && qy <= y1 + BOUNDARY_EPSILON
                    {
                        inside.push(ExactRotationPoint { n: rot.n, point: p });
                    }
                }
            }
        }
    }

    let mut crossing: Vec<LineClass> = Vec::new();
    for l in &classes.lines {
        let (lo, hi) = line_box_range(l.direction, box_bounds);
        let c = l.c.to_f64();
        let step = l.step.to_f64();
        let k_min = ((lo - c) / step - BOUNDARY_EPSILON).ceil() as i64;
        let k_max = ((hi - c) / step + BOUNDARY_EPSILON).floor() as i64;
        for k in k_min..=k_max {
            let mut copy = *l;
            copy.c =
                l.c.checked_add(Rational::from_int(k).checked_mul(l.step)?)?;
            crossing.push(copy);
        }
    }

    Ok(finalize_elements(inside, crossing))
}

/// Returns symmetry elements of `key` either modulo the lattice (`bounds: None`) or all lattice
/// translates meeting `options.bounds` (boundary included).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `bounds = [[x0, y0], [x1, y1]]` has non-finite entries,
/// `x0 > x1` or `y0 > y1`, or matches more than `1_000_000` rotation points or lines.
pub fn symmetry_elements_with(
    key: PlaneGroupKey,
    options: SymmetryElementsOptions,
) -> Result<SymmetryElements> {
    match options.bounds {
        None => Ok(symmetry_elements(key)),
        Some(box_bounds) => plane_elements_in_box(key, box_bounds),
    }
}

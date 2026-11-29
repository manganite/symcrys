//! Wyckoff positions, site symmetry, distances, and point orbits of the 17 plane groups.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::sync::OnceLock;

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::integers::gcd_u128;
use crate::linalg::{pow2, scale_of};
use crate::plane::affine::{
    ExactOperation2, IDENTITY_MAT2, IntMat2, IntVec2, Mat2, PlaneOperation, Vec2, apply_to_point2,
    compose2, det2_int, equal_mod_lattice2, format_operation2, mod1_rat, parse_operation2,
    parse_rational_str, reduce_mod_lattice2,
};
use crate::plane::cell::{SymmetryLineKind, element_classes, line_point};
use crate::plane::describe::{describe_plane_operation_raw, signed_primitive2};
use crate::plane::group_data::{
    PlaneSystem, centring_operations, centring_translations_rational, plane_group_entry,
    plane_group_operations, plane_group_system, plane_symmetry_directions,
};
use crate::plane::keys::PlaneGroupKey;
use crate::plane::lattice::dot2;
use crate::rational::Rational;
use crate::tolerances::{REDUCED_SLACK, ROUNDING_EPSILON, ToleranceKind, ToleranceOptions};

/// Maximum coordinate magnitude accepted for a point in the plane.
pub(crate) const MAX_COORDINATE: f64 = 1e6;

/// `ELEMENT_DENOMINATOR = 2^4 * 3^3 * 5 * 7 * 11 = 166320`.
const ELEMENT_DENOMINATOR: i64 = 166_320;

#[derive(Debug, Clone)]
pub(crate) struct PlaneWyckoffRow {
    pub multiplicity: usize,
    pub letter: String,
    pub site_symmetry: String,
    pub coordinates: Vec<String>,
}

/// Site symmetry of a point under a plane group (or list of plane operations).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SiteSymmetry {
    /// Ascending indices into `operations` fixing the snapped point modulo integer translations.
    pub operations: Vec<usize>,
    /// Point snapped onto its Wyckoff position (or symmetry element) in `[0, 1)`.
    pub point: Vec2,
    /// Multiplicity in the conventional cell.
    pub multiplicity: usize,
    /// `true` if no non-identity operation fixes the point (general position).
    pub general: bool,
}

/// Internal site symmetry carrying exact fixing operations.
#[derive(Debug, Clone)]
pub(crate) struct InternalPlaneSiteSymmetry {
    pub operations: Vec<usize>,
    pub point: Vec2,
    pub multiplicity: usize,
}

/// Distance of a point to a single Wyckoff position and the nearest point of that position.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PositionDistance {
    pub row: usize,
    pub point: Vec2,
    pub distance: f64,
}

/// One Wyckoff position of a plane group or plane point group in ITA order.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WyckoffPosition {
    /// Wyckoff letter (`"a"`, `"b"`, ...).
    pub letter: String,
    /// Multiplicity (conventional cell count for plane groups; equivalent directions for point
    /// groups).
    pub multiplicity: usize,
    /// Oriented site-symmetry symbol (no spaces, e.g. `".m."`, `"2mm"`).
    pub site_symmetry: String,
    /// Coordinate doublets of the `(0,0)+` set (e.g. `["x,0", "-x,0"]`).
    pub coordinates: Vec<String>,
    /// Representative edge in Miller (or Bravais–Miller) notation for plane point groups; `None`
    /// for plane groups.
    pub miller_indices: Option<String>,
    /// Ascending operation indices fixing the representative element.
    pub site_symmetry_operations: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Element {
    Point([Rational; 2]),
    Line {
        point: [Rational; 2],
        direction: IntVec2,
    },
}

fn first_representative_exceptions(key: PlaneGroupKey) -> &'static [&'static str] {
    match key {
        PlaneGroupKey::C2mm => &["0,1/2", "1/4,1/4"],
        _ => &[],
    }
}

fn centred_rat(a: Rational) -> Rational {
    let m = mod1_rat(a);
    if m.to_f64() > 0.5 {
        m.checked_sub(Rational::ONE).expect("sub fits")
    } else {
        m
    }
}

const fn apply_linear(m: IntMat2, d: IntVec2) -> IntVec2 {
    [
        m[0][0] * d[0] + m[0][1] * d[1],
        m[1][0] * d[0] + m[1][1] * d[1],
    ]
}

fn cross_rat(p: [Rational; 2], d: IntVec2) -> Rational {
    p[0].checked_mul(Rational::from_int(d[1]))
        .expect("mul fits")
        .checked_sub(
            p[1].checked_mul(Rational::from_int(d[0]))
                .expect("mul fits"),
        )
        .expect("sub fits")
}

fn same_mod1_vec(a: [Rational; 2], b: [Rational; 2]) -> bool {
    a[0].checked_sub(b[0]).expect("sub fits").is_integer()
        && a[1].checked_sub(b[1]).expect("sub fits").is_integer()
}

fn same_element(a: Element, b: Element) -> bool {
    match (a, b) {
        (Element::Point(pa), Element::Point(pb)) => same_mod1_vec(pa, pb),
        (
            Element::Line {
                point: pa,
                direction: da,
            },
            Element::Line {
                point: pb,
                direction: db,
            },
        ) => {
            da == db
                && cross_rat(pa, da)
                    .checked_sub(cross_rat(pb, da))
                    .expect("sub fits")
                    .is_integer()
        }
        _ => false,
    }
}

fn image_element(op: ExactOperation2, e: Element) -> Element {
    let pt = apply_to_point2(
        op,
        match e {
            Element::Point(p) | Element::Line { point: p, .. } => p,
        },
    )
    .expect("valid affine point image");
    match e {
        Element::Point(_) => Element::Point([mod1_rat(pt[0]), mod1_rat(pt[1])]),
        Element::Line { direction, .. } => Element::Line {
            point: pt,
            direction: signed_primitive2(apply_linear(op.matrix, direction)),
        },
    }
}

fn fixes_element(op: ExactOperation2, e: Element) -> bool {
    let pt = match e {
        Element::Point(p) | Element::Line { point: p, .. } => p,
    };
    if !same_mod1_vec(apply_to_point2(op, pt).expect("valid affine"), pt) {
        return false;
    }
    match e {
        Element::Point(_) => true,
        Element::Line { direction, .. } => apply_linear(op.matrix, direction) == direction,
    }
}

fn line_form(point: [Rational; 2], d: IntVec2) -> ([Rational; 2], usize) {
    let pivot = usize::from(d[0] == 0);
    let s = point[pivot]
        .checked_neg()
        .expect("neg fits")
        .checked_mul(Rational::new(1, d[pivot]).expect("pivot nonzero"))
        .expect("mul fits");
    let shifted = [
        point[0]
            .checked_add(s.checked_mul(Rational::from_int(d[0])).expect("mul fits"))
            .expect("add fits"),
        point[1]
            .checked_add(s.checked_mul(Rational::from_int(d[1])).expect("mul fits"))
            .expect("add fits"),
    ];
    let pt = if pivot == 0 {
        [Rational::ZERO, mod1_rat(shifted[1])]
    } else {
        [mod1_rat(shifted[0]), Rational::ZERO]
    };
    (pt, pivot)
}

#[allow(clippy::cast_precision_loss)]
fn line_key(point: [Rational; 2], d: IntVec2) -> (usize, usize, i64, usize, Rational) {
    let (pt, pivot) = line_form(point, d);
    let nz = d.iter().filter(|&&c| c != 0).count();
    let max_abs = d[0].abs().max(d[1].abs());
    let negs = d.iter().filter(|&&c| c < 0).count();
    (pivot, nz, max_abs, negs, pt[1 - pivot])
}

fn parametrization(e: Element) -> ExactOperation2 {
    match e {
        Element::Point(p) => ExactOperation2 {
            matrix: [[0, 0], [0, 0]],
            translation: p,
        },
        Element::Line { point, direction } => {
            let (pt, pivot) = line_form(point, direction);
            let row0 = if pivot == 0 {
                [direction[0], 0]
            } else {
                [0, direction[0]]
            };
            let row1 = if pivot == 0 {
                [direction[1], 0]
            } else {
                [0, direction[1]]
            };
            ExactOperation2 {
                matrix: [row0, row1],
                translation: pt,
            }
        }
    }
}

fn oriented_symbol(system: PlaneSystem, site: &[ExactOperation2]) -> String {
    if site.len() == 1 {
        return "1".to_string();
    }
    let rotations = site
        .iter()
        .filter(|op| det2_int(op.matrix).expect("unimodular") == 1)
        .count();
    let normals: Vec<IntVec2> = site
        .iter()
        .filter(|op| det2_int(op.matrix).expect("unimodular") == -1)
        .map(|op| {
            describe_plane_operation_raw(*op)
                .expect("reflection")
                .axis
                .expect("reflection has axis")
        })
        .collect();
    let parallel = |a: IntVec2, b: IntVec2| a[0] * b[1] - a[1] * b[0] == 0;
    let rot_tok = if rotations == 1 {
        ".".to_string()
    } else {
        rotations.to_string()
    };
    let mut out = rot_tok;
    for &set in plane_symmetry_directions(system) {
        let mut orbits: Vec<Vec<IntVec2>> = Vec::new();
        for &d in set {
            if orbits.iter().any(|o| o.iter().any(|&x| parallel(x, d))) {
                continue;
            }
            let orb: Vec<IntVec2> = set
                .iter()
                .copied()
                .filter(|&x| {
                    site.iter()
                        .any(|op| parallel(apply_linear(op.matrix, d), x))
                })
                .collect();
            orbits.push(orb);
        }
        let carrying = orbits
            .iter()
            .filter(|o| o.iter().any(|&x| normals.iter().any(|&m| parallel(m, x))))
            .count();
        if carrying == 0 {
            out.push('.');
        } else {
            for _ in 0..carrying {
                out.push('m');
            }
        }
    }
    out
}

fn parse_rat_pair(s: &str) -> [Rational; 2] {
    let (x, y) = s.split_once(',').expect("valid rational pair");
    [
        parse_rational_str(x).expect("valid rational x"),
        parse_rational_str(y).expect("valid rational y"),
    ]
}

fn cmp_rat(a: Rational, b: Rational) -> Ordering {
    (i128::from(a.num()) * i128::from(b.den())).cmp(&(i128::from(b.num()) * i128::from(a.den())))
}

static WYCKOFF_ROWS_CACHE: [OnceLock<Vec<PlaneWyckoffRow>>; 17] = [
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

struct WyckoffPosEntry {
    orbit: Vec<Element>,
    representative: Element,
    multiplicity: usize,
    site: Vec<ExactOperation2>,
}

fn collect_element_orbits(key: PlaneGroupKey, ops: &[ExactOperation2]) -> Vec<Vec<Element>> {
    let classes = element_classes(key);
    let mut special: Vec<Element> = Vec::new();
    for c_rp in &classes.rotations {
        special.push(Element::Point(c_rp.point));
    }
    for c_ln in &classes.lines {
        if c_ln.kind == SymmetryLineKind::Mirror {
            special.push(Element::Line {
                point: line_point(c_ln.direction, c_ln.c),
                direction: c_ln.direction,
            });
        }
    }

    let mut orbits: Vec<Vec<Element>> = Vec::new();
    for e in special {
        if orbits.iter().any(|o| o.iter().any(|&x| same_element(x, e))) {
            continue;
        }
        let mut orbit = Vec::new();
        for &op in ops {
            let im = image_element(op, e);
            if !orbit.iter().any(|&x| same_element(x, im)) {
                orbit.push(im);
            }
        }
        orbits.push(orbit);
    }
    orbits
}

fn pick_orbit_representative(
    orbit: &[Element],
    exceptions: &[[Rational; 2]],
    used: &mut BTreeSet<usize>,
) -> Element {
    match orbit[0] {
        Element::Point(_) => {
            if let Some((idx, &exc)) = exceptions.iter().enumerate().find(|(_, p)| {
                orbit.iter().any(|&x| match x {
                    Element::Point(q) => same_mod1_vec(q, **p),
                    Element::Line { .. } => false,
                })
            }) {
                used.insert(idx);
                Element::Point(exc)
            } else {
                *orbit
                    .iter()
                    .min_by(|&&a, &&b| {
                        let (Element::Point(pa), Element::Point(pb)) = (a, b) else {
                            unreachable!()
                        };
                        cmp_rat(centred_rat(pa[1]), centred_rat(pb[1]))
                            .then_with(|| cmp_rat(centred_rat(pa[0]), centred_rat(pb[0])))
                    })
                    .expect("nonempty orbit")
            }
        }
        Element::Line { .. } => *orbit
            .iter()
            .min_by(|&&a, &&b| {
                let (
                    Element::Line {
                        point: pa,
                        direction: da,
                    },
                    Element::Line {
                        point: pb,
                        direction: db,
                    },
                ) = (a, b)
                else {
                    unreachable!()
                };
                let ka = line_key(pa, da);
                let kb = line_key(pb, db);
                (ka.0, ka.1, ka.2, ka.3)
                    .cmp(&(kb.0, kb.1, kb.2, kb.3))
                    .then_with(|| cmp_rat(ka.4, kb.4))
            })
            .expect("nonempty orbit"),
    }
}

fn cmp_pos_entries(a: &WyckoffPosEntry, b: &WyckoffPosEntry) -> Ordering {
    a.multiplicity
        .cmp(&b.multiplicity)
        .then_with(|| match (a.representative, b.representative) {
            (Element::Point(_), Element::Line { .. }) => Ordering::Less,
            (Element::Line { .. }, Element::Point(_)) => Ordering::Greater,
            (Element::Point(_), Element::Point(_)) => {
                let low_a = a
                    .orbit
                    .iter()
                    .filter_map(|e| match *e {
                        Element::Point(p) => Some(p),
                        Element::Line { .. } => None,
                    })
                    .min_by(|pa, pb| cmp_rat(pa[0], pb[0]).then_with(|| cmp_rat(pa[1], pb[1])))
                    .expect("point orbit");
                let low_b = b
                    .orbit
                    .iter()
                    .filter_map(|e| match *e {
                        Element::Point(p) => Some(p),
                        Element::Line { .. } => None,
                    })
                    .min_by(|pa, pb| cmp_rat(pa[0], pb[0]).then_with(|| cmp_rat(pa[1], pb[1])))
                    .expect("point orbit");
                cmp_rat(low_a[0], low_b[0]).then_with(|| cmp_rat(low_a[1], low_b[1]))
            }
            (Element::Line { .. }, Element::Line { .. }) => {
                let key_of = |orb: &[Element]| {
                    orb.iter()
                        .filter_map(|e| match *e {
                            Element::Line { point, direction } => Some(line_key(point, direction)),
                            Element::Point(_) => None,
                        })
                        .min_by(|ka, kb| {
                            (ka.0, ka.1, ka.2, ka.3)
                                .cmp(&(kb.0, kb.1, kb.2, kb.3))
                                .then_with(|| cmp_rat(ka.4, kb.4))
                        })
                        .expect("line orbit")
                };
                let ka = key_of(&a.orbit);
                let kb = key_of(&b.orbit);
                (ka.0, ka.1, ka.2, ka.3)
                    .cmp(&(kb.0, kb.1, kb.2, kb.3))
                    .then_with(|| cmp_rat(ka.4, kb.4))
            }
        })
}

pub(crate) fn plane_wyckoff_rows(key: PlaneGroupKey) -> &'static [PlaneWyckoffRow] {
    WYCKOFF_ROWS_CACHE[key.number() - 1].get_or_init(|| {
        let entry = plane_group_entry(key);
        let ops = plane_group_operations(key);
        let centrings = centring_operations(entry);
        let own_ops = &ops[..ops.len() / centrings.len()];

        let orbits = collect_element_orbits(key, ops);
        let exceptions: Vec<[Rational; 2]> = first_representative_exceptions(key)
            .iter()
            .map(|s| parse_rat_pair(s))
            .collect();
        let mut used = BTreeSet::new();

        let mut positions: Vec<WyckoffPosEntry> = orbits
            .into_iter()
            .map(|orbit| {
                let representative = pick_orbit_representative(&orbit, &exceptions, &mut used);
                let site: Vec<ExactOperation2> = ops
                    .iter()
                    .copied()
                    .filter(|&op| fixes_element(op, representative))
                    .collect();
                let multiplicity = ops.len() / site.len();
                WyckoffPosEntry {
                    orbit,
                    representative,
                    multiplicity,
                    site,
                }
            })
            .collect();

        assert_eq!(
            used.len(),
            exceptions.len(),
            "unused exception representative for {key}"
        );
        positions.sort_by(cmp_pos_entries);

        let system = plane_group_system(key);
        let letters: Vec<char> = ('a'..='z').collect();
        let mut special_rows: Vec<PlaneWyckoffRow> = positions
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let param = parametrization(p.representative);
                let mut images: Vec<ExactOperation2> = Vec::new();
                for &op in own_ops {
                    let im = reduce_mod_lattice2(compose2(op, param).expect("valid composition"));
                    if !images.iter().any(|&x| {
                        centrings.iter().any(|&c| {
                            equal_mod_lattice2(compose2(c, x).expect("valid c"), im)
                                .expect("eq mod lattice")
                        })
                    }) {
                        images.push(im);
                    }
                }
                PlaneWyckoffRow {
                    multiplicity: p.multiplicity,
                    letter: letters[i].to_string(),
                    site_symmetry: oriented_symbol(system, &p.site),
                    coordinates: images.into_iter().map(format_operation2).collect(),
                }
            })
            .collect();

        let general = PlaneWyckoffRow {
            multiplicity: ops.len(),
            letter: letters[special_rows.len()].to_string(),
            site_symmetry: "1".to_string(),
            coordinates: own_ops.iter().copied().map(format_operation2).collect(),
        };

        let mut all = Vec::with_capacity(special_rows.len() + 1);
        all.push(general);
        special_rows.reverse();
        all.extend(special_rows);
        all
    })
}

static WYCKOFF_SITE_OPS_CACHE: [OnceLock<Vec<Vec<usize>>>; 17] = [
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

pub(crate) fn plane_wyckoff_site_operations(key: PlaneGroupKey) -> &'static [Vec<usize>] {
    WYCKOFF_SITE_OPS_CACHE[key.number() - 1].get_or_init(|| {
        let ops = plane_group_operations(key);
        plane_wyckoff_rows(key)
            .iter()
            .map(|row| {
                let position =
                    parse_operation2(&row.coordinates[0]).expect("valid wyckoff triplet");
                ops.iter()
                    .enumerate()
                    .filter_map(|(i, &op)| {
                        if equal_mod_lattice2(
                            compose2(op, position).expect("valid composition"),
                            position,
                        )
                        .expect("eq mod lattice")
                        {
                            Some(i)
                        } else {
                            None
                        }
                    })
                    .collect()
            })
            .collect()
    })
}

// --- Points, Distances, Site Symmetry & Point Orbits ---------------------------------------------

pub(crate) fn check_plane_point(point: Vec2) -> Result<()> {
    if !point[0].is_finite() || !point[1].is_finite() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("A point of the plane must have two finite coordinates, not {point:?}"),
        ));
    }
    if point[0].abs() > MAX_COORDINATE || point[1].abs() > MAX_COORDINATE {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "A point of the plane has coordinates of at most {MAX_COORDINATE} in magnitude, not {point:?}: reduce it modulo integer translations first"
            ),
        ));
    }
    Ok(())
}

#[inline]
#[must_use]
pub(crate) fn mod1_f64(v: f64) -> f64 {
    let r = v - v.floor();
    if r >= 1.0 || r == 0.0 { 0.0 } else { r }
}

#[inline]
#[must_use]
fn image_plain(op: &PlaneOperation, p: Vec2) -> Vec2 {
    [
        #[allow(clippy::cast_precision_loss)]
        {
            (op.matrix[0][0] as f64) * p[0] + (op.matrix[0][1] as f64) * p[1] + op.translation[0]
        },
        #[allow(clippy::cast_precision_loss)]
        {
            (op.matrix[1][0] as f64) * p[0] + (op.matrix[1][1] as f64) * p[1] + op.translation[1]
        },
    ]
}

#[inline]
#[must_use]
fn same_mod_lattice_f64(p: Vec2, q: Vec2, tol: f64) -> bool {
    let d0 = p[0] - q[0];
    let d1 = p[1] - q[1];
    (d0 - d0.round()).abs() < tol && (d1 - d1.round()).abs() < tol
}

#[derive(Debug, Clone)]
pub(crate) struct GroupData2 {
    pub ops: Vec<PlaneOperation>,
    pub table: Vec<Vec<usize>>,
}

static GROUP_DATA_CACHE: [OnceLock<GroupData2>; 17] = [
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

pub(crate) fn group_data_plane(key: PlaneGroupKey) -> &'static GroupData2 {
    GROUP_DATA_CACHE[key.number() - 1].get_or_init(|| {
        let exact = plane_group_operations(key);
        let ops: Vec<PlaneOperation> = exact
            .iter()
            .copied()
            .map(ExactOperation2::to_plain)
            .collect();
        let table = exact
            .iter()
            .map(|&a| {
                exact
                    .iter()
                    .map(|&b| {
                        let prod = compose2(a, b).expect("valid group composition");
                        exact
                            .iter()
                            .position(|&op| equal_mod_lattice2(op, prod).expect("eq mod lattice"))
                            .expect("plane group closed modulo lattice")
                    })
                    .collect()
            })
            .collect();
        GroupData2 { ops, table }
    })
}

pub(crate) fn list_group_data(operations: &[ExactOperation2]) -> Result<GroupData2> {
    if operations.is_empty() {
        return Ok(GroupData2 {
            ops: vec![ExactOperation2::IDENTITY.to_plain()],
            table: vec![vec![0]],
        });
    }
    for i in 0..operations.len() {
        for j in 0..i {
            if equal_mod_lattice2(operations[i], operations[j])? {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "Operations {j} and {i} ({}) are equal modulo integer translations: give one operation per coset",
                        format_operation2(operations[i])
                    ),
                ));
            }
        }
    }
    let mut table = Vec::with_capacity(operations.len());
    for (i, &a) in operations.iter().enumerate() {
        let mut row = Vec::with_capacity(operations.len());
        for (j, &b) in operations.iter().enumerate() {
            let prod = compose2(a, b)?;
            let idx = operations
                .iter()
                .position(|&op| equal_mod_lattice2(op, prod).unwrap_or(false))
                .ok_or_else(|| {
                    SymcrysError::new(
                        ErrorKind::InvalidInput,
                        format!(
                            "The operations are not a group: product of operations {i} and {j} ({}) is missing modulo integer translations",
                            format_operation2(reduce_mod_lattice2(prod))
                        ),
                    )
                })?;
            row.push(idx);
        }
        table.push(row);
    }
    Ok(GroupData2 {
        ops: operations
            .iter()
            .copied()
            .map(ExactOperation2::to_plain)
            .collect(),
        table,
    })
}

#[derive(Debug, Clone, PartialEq)]
struct PlainParsedExpr {
    matrix: [[f64; 2]; 2],
    translation: Vec2,
}

#[allow(clippy::cast_precision_loss)]
fn parse_expr_plain(expr: &str) -> PlainParsedExpr {
    let op = parse_operation2(expr).expect("valid wyckoff coordinate expression");
    PlainParsedExpr {
        matrix: [
            [op.matrix[0][0] as f64, op.matrix[0][1] as f64],
            [op.matrix[1][0] as f64, op.matrix[1][1] as f64],
        ],
        translation: [op.translation[0].to_f64(), op.translation[1].to_f64()],
    }
}

#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn numerator_elem(v: f64) -> i64 {
    (v * (ELEMENT_DENOMINATOR as f64)).round() as i64
}

#[allow(clippy::cast_precision_loss)]
fn on_fraction(n: i64) -> f64 {
    let rem = n.rem_euclid(ELEMENT_DENOMINATOR);
    (rem as f64) / (ELEMENT_DENOMINATOR as f64)
}

#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn onto_line(p: Vec2, n: IntVec2, c: f64) -> (Vec2, f64) {
    let n0 = n[0] as f64;
    let n1 = n[1] as f64;
    let np = n0 * p[0] + n1 * p[1];
    let nc = numerator_elem(c);
    let nc_f = (nc as f64) / (ELEMENT_DENOMINATOR as f64);
    let shift_int = (np - nc_f).round() as i64;
    let total_n = nc + shift_int * ELEMENT_DENOMINATOR;
    let s = (np - (total_n as f64) / (ELEMENT_DENOMINATOR as f64)) / (n0.abs() + n1.abs());
    let d = s.abs();
    if n[1] == 0 {
        ([on_fraction(total_n), p[1]], d)
    } else if n[0] == 0 {
        ([p[0], on_fraction(total_n)], d)
    } else {
        ([p[0] - s * n0.signum(), p[1] - s * n1.signum()], d)
    }
}

const fn bezout(a: i64, b: i64) -> (i64, i64, i64) {
    let (mut r0, mut r1, mut u0, mut u1, mut v0, mut v1) = (a, b, 1_i64, 0_i64, 0_i64, 1_i64);
    while r1 != 0 {
        let q = r0 / r1;
        let nr = r0 - q * r1;
        let nu = u0 - q * u1;
        let nv = v0 - q * v1;
        r0 = r1;
        r1 = nr;
        u0 = u1;
        u1 = nu;
        v0 = v1;
        v1 = nv;
    }
    if r0 < 0 {
        (-r0, -u0, -v0)
    } else {
        (r0, u0, v0)
    }
}

#[inline]
fn is_lattice_translation(op: &PlaneOperation) -> bool {
    op.matrix == IDENTITY_MAT2
        && op
            .translation
            .iter()
            .all(|&v| (v - v.round()).abs() < ROUNDING_EPSILON)
}

#[derive(Clone, Copy)]
enum FixedSetKind {
    WholePlane,
    RotationPoint,
    MirrorLine(IntVec2),
}

struct BestSiteMatch {
    indices: Vec<usize>,
    distance: f64,
    on: Vec2,
}

fn consider_site_candidate(
    ops: &[PlaneOperation],
    tolerance: f64,
    best: &mut Option<BestSiteMatch>,
    on: Vec2,
    fixed_kind: FixedSetKind,
    distance: f64,
) {
    if distance >= tolerance || distance.is_nan() {
        return;
    }
    let fixes_direction = |op: &PlaneOperation, d: IntVec2| {
        op.matrix[0][0] * d[0] + op.matrix[0][1] * d[1] == d[0]
            && op.matrix[1][0] * d[0] + op.matrix[1][1] * d[1] == d[1]
    };
    let indices: Vec<usize> = match fixed_kind {
        FixedSetKind::WholePlane => ops
            .iter()
            .enumerate()
            .filter_map(|(i, op)| is_lattice_translation(op).then_some(i))
            .collect(),
        FixedSetKind::RotationPoint => ops
            .iter()
            .enumerate()
            .filter_map(|(i, op)| {
                same_mod_lattice_f64(image_plain(op, on), on, ROUNDING_EPSILON).then_some(i)
            })
            .collect(),
        FixedSetKind::MirrorLine(d) => ops
            .iter()
            .enumerate()
            .filter_map(|(i, op)| {
                (fixes_direction(op, d)
                    && same_mod_lattice_f64(image_plain(op, on), on, ROUNDING_EPSILON))
                .then_some(i)
            })
            .collect(),
    };

    let replace = match best {
        None => true,
        Some(b) => {
            indices.len() > b.indices.len()
                || (indices.len() == b.indices.len() && distance < b.distance)
        }
    };
    if replace {
        *best = Some(BestSiteMatch {
            indices,
            distance,
            on,
        });
    }
}

#[inline]
fn apart_mod1(x: Vec2, y: Vec2) -> f64 {
    let d0 = x[0] - y[0];
    let d1 = x[1] - y[1];
    (d0 - d0.round()).abs().max((d1 - d1.round()).abs())
}

#[allow(clippy::cast_precision_loss)]
fn scan_rotation_sites(
    op: &PlaneOperation,
    ops: &[PlaneOperation],
    p: Vec2,
    tolerance: f64,
    best: &mut Option<BestSiteMatch>,
) {
    let a = op.matrix[0][0];
    let b = op.matrix[0][1];
    let c = op.matrix[1][0];
    let d = op.matrix[1][1];
    let w = [mod1_f64(op.translation[0]), mod1_f64(op.translation[1])];
    let m = [[1 - a, -b], [-c, 1 - d]];
    let dm = (m[0][0] * m[1][1] - m[0][1] * m[1][0]) as f64;
    let t0 = [
        ((m[0][0] as f64) * p[0] + (m[0][1] as f64) * p[1] - w[0]).round(),
        ((m[1][0] as f64) * p[0] + (m[1][1] as f64) * p[1] - w[1]).round(),
    ];
    for i in -1..=1 {
        for j in -1..=1 {
            let rhs0 = w[0] + t0[0] + f64::from(i);
            let rhs1 = w[1] + t0[1] + f64::from(j);
            let x0 = ((m[1][1] as f64) * rhs0 - (m[0][1] as f64) * rhs1) / dm;
            let x1 = (-(m[1][0] as f64) * rhs0 + (m[0][0] as f64) * rhs1) / dm;
            let on = [
                on_fraction(numerator_elem(x0)),
                on_fraction(numerator_elem(x1)),
            ];
            consider_site_candidate(
                ops,
                tolerance,
                best,
                on,
                FixedSetKind::RotationPoint,
                apart_mod1(p, on),
            );
        }
    }
}

#[allow(clippy::cast_precision_loss)]
fn scan_reflection_sites(
    op: &PlaneOperation,
    ops: &[PlaneOperation],
    p: Vec2,
    tolerance: f64,
    best: &mut Option<BestSiteMatch>,
) {
    let a = op.matrix[0][0];
    let b = op.matrix[0][1];
    let c = op.matrix[1][0];
    let d = op.matrix[1][1];
    let w = [mod1_f64(op.translation[0]), mod1_f64(op.translation[1])];
    let rows = [[1 - a, -b], [-c, 1 - d]];
    let k = usize::from(rows[0][0] == 0 && rows[0][1] == 0);
    let n = signed_primitive2(rows[k]);
    let g = if rows[k][0] != 0 {
        rows[k][0] / n[0]
    } else {
        rows[k][1] / n[1]
    };
    let other = rows[1 - k];
    let h = if other[0] != 0 {
        other[0] / n[0]
    } else if other[1] != 0 {
        other[1] / n[1]
    } else {
        0
    };
    let (lambda, u, v) = bezout(g, h);
    let is_fractional = |x: f64| (x - x.round()).abs() > ROUNDING_EPSILON;
    for t in 0..lambda {
        let line = ((u as f64) * w[k] + (v as f64) * w[1 - k] + (t as f64)) / (lambda as f64);
        if is_fractional((g as f64) * line - w[k]) || is_fractional((h as f64) * line - w[1 - k]) {
            continue;
        }
        let (on, distance) = onto_line(p, n, line);
        consider_site_candidate(
            ops,
            tolerance,
            best,
            on,
            FixedSetKind::MirrorLine([-n[1], n[0]]),
            distance,
        );
    }
}

pub(crate) fn site_symmetry_in(
    data: &GroupData2,
    point: Vec2,
    tolerance: f64,
) -> Result<InternalPlaneSiteSymmetry> {
    check_plane_point(point)?;
    let ops = &data.ops;
    let p = [mod1_f64(point[0]), mod1_f64(point[1])];
    let mut best: Option<BestSiteMatch> = None;

    for op in ops {
        let a = op.matrix[0][0];
        let b = op.matrix[0][1];
        let c = op.matrix[1][0];
        let d = op.matrix[1][1];
        let det = a * d - b * c;
        if a == 1 && b == 0 && c == 0 && d == 1 {
            if is_lattice_translation(op) {
                consider_site_candidate(
                    ops,
                    tolerance,
                    &mut best,
                    p,
                    FixedSetKind::WholePlane,
                    0.0,
                );
            }
        } else if det == 1 {
            scan_rotation_sites(op, ops, p, tolerance, &mut best);
        } else {
            scan_reflection_sites(op, ops, p, tolerance, &mut best);
        }
    }

    let b = best.expect("identity is always at distance 0");
    let q = [mod1_f64(b.on[0]), mod1_f64(b.on[1])];
    Ok(InternalPlaneSiteSymmetry {
        multiplicity: ops.len() / b.indices.len(),
        operations: b.indices,
        point: q,
    })
}

pub(crate) fn orbit_in(
    data: &GroupData2,
    site: &InternalPlaneSiteSymmetry,
) -> Vec<(Vec2, Vec<usize>)> {
    let ops = &data.ops;
    let table = &data.table;
    let mut done = vec![false; ops.len()];
    let mut out = Vec::new();
    for (i, op) in ops.iter().enumerate() {
        if done[i] {
            continue;
        }
        let mut coset_set = BTreeSet::new();
        for &h in &site.operations {
            let j = table[i][h];
            done[j] = true;
            coset_set.insert(j);
        }
        let im = image_plain(op, site.point);
        out.push((
            [mod1_f64(im[0]), mod1_f64(im[1])],
            coset_set.into_iter().collect(),
        ));
    }
    out
}

fn free_directions_plain(m: [[f64; 2]; 2]) -> Vec<IntVec2> {
    let mut cols: Vec<IntVec2> = (0..2)
        .filter_map(|k| {
            #[allow(clippy::cast_possible_truncation)]
            let c0 = m[0][k].round() as i64;
            #[allow(clippy::cast_possible_truncation)]
            let c1 = m[1][k].round() as i64;
            if c0 != 0 || c1 != 0 {
                Some([c0, c1])
            } else {
                None
            }
        })
        .collect();
    if cols.len() == 2 && (cols[0][0] * cols[1][1] - cols[0][1] * cols[1][0]) == 0 {
        cols.truncate(1);
    }
    cols
}

fn cartesian2(b: Mat2, r: Vec2) -> Vec2 {
    [
        b[0][0] * r[0] + b[0][1] * r[1],
        b[1][0] * r[0] + b[1][1] * r[1],
    ]
}

/// `v` divided by a power of 2 near its largest component, together with that scale and exponent.
#[allow(clippy::cast_possible_truncation)]
fn scaled2(v: Vec2) -> (Vec2, f64, i32) {
    let s = scale_of(v[0].abs().max(v[1].abs()));
    ([v[0] / s, v[1] / s], s, s.log2().round() as i32)
}

/// `a·b/(b·b)` for power-of-two scaled vectors, returning `0.0` when orthogonal within rounding.
fn projection_ratio(a: (Vec2, f64, i32), b: (Vec2, f64, i32)) -> f64 {
    let q = dot2(a.0, b.0) / dot2(b.0, b.0);
    let rounding = 4.0 * f64::EPSILON * a.0[0].hypot(a.0[1]) / b.0[0].hypot(b.0[1]);
    if q.abs() <= rounding {
        0.0
    } else {
        q * pow2(a.2 - b.2)
    }
}

/// Nearest point of the line `R·v` (`v` a primitive integer vector) to `r`, both in lattice
/// coordinates, in basis `b`: returns `(t, d)` where `t` is the multiple of `v` and `d` is the
/// Euclidean distance. Computes in lattice coordinates so a long cell edge does not swamp a short
/// one.
#[allow(clippy::cast_precision_loss)]
fn nearest_on_line(r: Vec2, v: IntVec2, b: Mat2) -> (f64, f64) {
    let w = complement_vec2(v);
    let along = r[0] * (w[1] as f64) - r[1] * (w[0] as f64);
    let across = (v[0] as f64) * r[1] - (v[1] as f64) * r[0];
    let y = scaled2(cartesian2(b, [v[0] as f64, v[1] as f64]));
    let z = scaled2(cartesian2(b, [w[0] as f64, w[1] as f64]));
    let p = scaled2([b[0][0], b[1][0]]);
    let q = scaled2([b[0][1], b[1][1]]);
    let det = (p.0[0] * q.0[1] - q.0[0] * p.0[1]).abs();
    let height = (det / y.0[0].hypot(y.0[1])) * pow2(p.2 + q.2 - y.2);
    let t = if across == 0.0 {
        along
    } else {
        along + across * projection_ratio(z, y)
    };
    (t, across.abs() * height)
}

struct ReducedBasis2 {
    u: [IntVec2; 2],
    a: Vec2,
    b: Vec2,
}

const MAX_SAFE_INT_F64: f64 = 9_007_199_254_740_992.0; // 2^53
const MAX_SAFE_INT_I64: i128 = 9_007_199_254_740_991; // 2^53 - 1
const MAX_LINE_SHIFT_F64: f64 = 4_503_599_627_370_496.0; // 2^52

fn reduced_basis2(basis: Mat2) -> Result<ReducedBasis2> {
    let mut a = [basis[0][0], basis[1][0]];
    let mut b = [basis[0][1], basis[1][1]];
    let mut ua = [1_i64, 0];
    let mut ub = [0_i64, 1];
    for _ in 0..200 {
        let common = scaled2(a).1.max(scaled2(b).1);
        let ac = [a[0] / common, a[1] / common];
        let bc = [b[0] / common, b[1] / common];
        if dot2(ac, ac) > dot2(bc, bc) {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut ua, &mut ub);
        }
        let mu = projection_ratio(scaled2(b), scaled2(a));
        if mu.abs() <= f64::midpoint(1.0, REDUCED_SLACK) {
            return Ok(ReducedBasis2 { u: [ua, ub], a, b });
        }
        let m = mu.round();
        #[allow(clippy::cast_possible_truncation)]
        let m_i128 = i128::from(m as i64);
        let next0 = i128::from(ub[0]) - m_i128 * i128::from(ua[0]);
        let next1 = i128::from(ub[1]) - m_i128 * i128::from(ua[1]);
        if !(mu.abs() < MAX_SAFE_INT_F64
            && next0.abs() <= MAX_SAFE_INT_I64
            && next1.abs() <= MAX_SAFE_INT_I64)
        {
            return Err(SymcrysError::new(
                ErrorKind::InvalidGeometry,
                format!(
                    "wyckoff_distances: the basis {basis:?} is too oblique to be reduced in doubles: a step of the reduction needs a multiple of one edge beyond 2^53"
                ),
            ));
        }
        b = [b[0] - m * a[0], b[1] - m * a[1]];
        ub = [
            i64::try_from(next0).expect("bounded by 2^53"),
            i64::try_from(next1).expect("bounded by 2^53"),
        ];
    }
    Err(SymcrysError::new(
        ErrorKind::InvalidGeometry,
        format!("reducedBasis: no reduced basis of {basis:?} after 200 steps"),
    ))
}

const fn complement_vec2(v: IntVec2) -> IntVec2 {
    let (mut r0, mut r1, mut x0, mut x1, mut y0, mut y1) = (v[0], v[1], 1_i64, 0_i64, 0_i64, 1_i64);
    while r1 != 0 {
        let q = r0.div_euclid(r1);
        let nr = r0 - q * r1;
        let nx = x0 - q * x1;
        let ny = y0 - q * y1;
        r0 = r1;
        r1 = nr;
        x0 = x1;
        x1 = nx;
        y0 = y1;
        y1 = ny;
    }
    [-y0 * r0, x0 * r0]
}

#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn nearest_to_line_element(
    point: Vec2,
    c: Vec2,
    free_dir: IntVec2,
    basis: Option<Mat2>,
    best_pt: &mut Vec2,
    best_dist: &mut f64,
) -> Result<()> {
    let g_u = gcd_u128(
        u128::from(free_dir[0].unsigned_abs()),
        u128::from(free_dir[1].unsigned_abs()),
    );
    let g_i = i64::try_from(g_u).expect("gcd fits");
    let v = [free_dir[0] / g_i, free_dir[1] / g_i];
    if let Some(b) = basis {
        let w = complement_vec2(v);
        let q = [point[0] - c[0], point[1] - c[1]];
        let k0 = ((v[0] as f64) * q[1] - (v[1] as f64) * q[0]).round() as i64;
        for k in (k0 - 1)..=(k0 + 1) {
            let origin = [c[0] + (k * w[0]) as f64, c[1] + (k * w[1]) as f64];
            let r = [point[0] - origin[0], point[1] - origin[1]];
            let (t, d) = nearest_on_line(r, v, b);
            if !t.is_finite() || t.abs() >= MAX_LINE_SHIFT_F64 {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidGeometry,
                    format!(
                        "wyckoff_distances: the nearest point of a line position lies {} lattice translations along the line in the basis {b:?}: its coordinates cannot be given in doubles",
                        t.abs()
                    ),
                ));
            }
            if d < *best_dist {
                *best_dist = d;
                *best_pt = [origin[0] + t * (v[0] as f64), origin[1] + t * (v[1] as f64)];
            }
        }
    } else {
        let n = signed_primitive2([v[1], -v[0]]);
        let (on, d) = onto_line(point, n, (n[0] as f64) * c[0] + (n[1] as f64) * c[1]);
        if d < *best_dist {
            *best_dist = d;
            *best_pt = on;
        }
    }
    Ok(())
}

#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn nearest_to_point_element(
    point: Vec2,
    c: Vec2,
    basis_pair: Option<(Mat2, &ReducedBasis2)>,
    best_pt: &mut Vec2,
    best_dist: &mut f64,
) {
    let base = [(point[0] - c[0]).round(), (point[1] - c[1]).round()];
    if let Some((b, red)) = basis_pair {
        let q = [point[0] - c[0] - base[0], point[1] - c[1] - base[1]];
        let r_cart = cartesian2(b, q);
        let det_u = (red.u[0][0] * red.u[1][1] - red.u[1][0] * red.u[0][1]) as f64;
        let m0_x =
            (((red.u[1][1] as f64) * q[0] - (red.u[1][0] as f64) * q[1]) / det_u).round() as i64;
        let m0_y =
            (((red.u[0][0] as f64) * q[1] - (red.u[0][1] as f64) * q[0]) / det_u).round() as i64;
        for i in -1..=1 {
            for j in -1..=1 {
                let mx = (m0_x + i) as f64;
                let my = (m0_y + j) as f64;
                let d = (r_cart[0] - mx * red.a[0] - my * red.b[0])
                    .hypot(r_cart[1] - mx * red.a[1] - my * red.b[1]);
                if d < *best_dist {
                    *best_dist = d;
                    *best_pt = [
                        c[0] + base[0] + (red.u[0][0] as f64) * mx + (red.u[1][0] as f64) * my,
                        c[1] + base[1] + (red.u[0][1] as f64) * mx + (red.u[1][1] as f64) * my,
                    ];
                }
            }
        }
    } else {
        for i in -1..=1 {
            for j in -1..=1 {
                let origin = [c[0] + base[0] + f64::from(i), c[1] + base[1] + f64::from(j)];
                let d = (point[0] - origin[0])
                    .abs()
                    .max((point[1] - origin[1]).abs());
                if d < *best_dist {
                    *best_dist = d;
                    *best_pt = [
                        on_fraction(numerator_elem(origin[0])),
                        on_fraction(numerator_elem(origin[1])),
                    ];
                }
            }
        }
    }
}

pub(crate) fn plane_wyckoff_distances(
    key: PlaneGroupKey,
    given: Vec2,
    basis: Option<Mat2>,
) -> Result<Vec<PositionDistance>> {
    check_plane_point(given)?;
    // Reduced lazily when a point position needs it, so groups without one do not depend on it.
    let mut reduced_once: Option<ReducedBasis2> = None;
    let point = [mod1_f64(given[0]), mod1_f64(given[1])];
    let entry = plane_group_entry(key);
    let mut centrings = vec![[0.0_f64, 0.0_f64]];
    for c in centring_translations_rational(entry) {
        centrings.push([c[0].to_f64(), c[1].to_f64()]);
    }

    let mut results = Vec::new();
    for (row_idx, row) in plane_wyckoff_rows(key).iter().enumerate() {
        let mut best_pt = point;
        let mut best_dist = f64::INFINITY;

        for expr in &row.coordinates {
            let op = parse_expr_plain(expr);
            let free = free_directions_plain(op.matrix);
            for &shift in &centrings {
                let c = [op.translation[0] + shift[0], op.translation[1] + shift[1]];
                if free.len() == 2 {
                    best_pt = point;
                    best_dist = 0.0;
                } else if free.len() == 1 {
                    nearest_to_line_element(
                        point,
                        c,
                        free[0],
                        basis,
                        &mut best_pt,
                        &mut best_dist,
                    )?;
                } else {
                    let basis_pair = if let Some(b) = basis {
                        if reduced_once.is_none() {
                            reduced_once = Some(reduced_basis2(b)?);
                        }
                        Some((b, reduced_once.as_ref().expect("initialized above")))
                    } else {
                        None
                    };
                    nearest_to_point_element(point, c, basis_pair, &mut best_pt, &mut best_dist);
                }
            }
        }

        results.push(PositionDistance {
            row: row_idx,
            point: [mod1_f64(best_pt[0]), mod1_f64(best_pt[1])],
            distance: best_dist,
        });
    }

    Ok(results)
}

pub(crate) fn plane_position(
    key: PlaneGroupKey,
    point: Vec2,
    options: ToleranceOptions,
) -> Result<PositionDistance> {
    let tol = options.resolve(ToleranceKind::Points)?;
    let rows = plane_wyckoff_rows(key);
    let mut within: Vec<PositionDistance> = plane_wyckoff_distances(key, point, None)?
        .into_iter()
        .filter(|d| d.distance < tol)
        .collect();
    within.sort_by(|a, b| {
        rows[a.row]
            .multiplicity
            .cmp(&rows[b.row].multiplicity)
            .then_with(|| a.distance.total_cmp(&b.distance))
    });
    Ok(within
        .into_iter()
        .next()
        .expect("general position within any tolerance"))
}

pub(crate) fn plane_site_of_position(
    key: PlaneGroupKey,
    point: Vec2,
    options: ToleranceOptions,
) -> Result<InternalPlaneSiteSymmetry> {
    let pos = plane_position(key, point, options)?;
    let rows = plane_wyckoff_rows(key);
    let multiplicity = rows[pos.row].multiplicity;
    let data = group_data_plane(key);
    let ops = &data.ops;
    let order = ops.len() / multiplicity;

    let mut scored: Vec<(usize, f64)> = ops
        .iter()
        .enumerate()
        .map(|(i, op)| {
            let im = image_plain(op, pos.point);
            let d0 = im[0] - pos.point[0];
            let d1 = im[1] - pos.point[1];
            let offset = (d0 - d0.round()).abs().max((d1 - d1.round()).abs());
            (i, offset)
        })
        .collect();
    scored.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    let mut indices: Vec<usize> = scored.into_iter().take(order).map(|e| e.0).collect();
    indices.sort_unstable();

    Ok(InternalPlaneSiteSymmetry {
        operations: indices,
        point: pos.point,
        multiplicity,
    })
}

pub(crate) fn plane_wyckoff_position_of(
    key: PlaneGroupKey,
    point: Vec2,
    options: ToleranceOptions,
) -> Result<usize> {
    Ok(plane_position(key, point, options)?.row)
}

pub(crate) fn plane_orbit(
    key: PlaneGroupKey,
    point: Vec2,
    options: ToleranceOptions,
) -> Result<Vec<(Vec2, Vec<usize>)>> {
    let site = plane_site_of_position(key, point, options)?;
    Ok(orbit_in(group_data_plane(key), &site))
}

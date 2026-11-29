//! Wyckoff positions and edge crystal forms of the 10 plane point groups.

use std::fmt;
use std::sync::OnceLock;

use crate::integers::gcd_u128;
use crate::plane::affine::{IDENTITY_MAT2, IntMat2, IntVec2, mat2_mul_int, parse_operation2};
use crate::plane::group_data::{
    plane_point_group_operations, plane_point_group_system, symmorphic_plane_group,
};
use crate::plane::keys::PlanePointGroupKey;
use crate::plane::lattice::plane_holohedry;
use crate::plane::wyckoff::{WyckoffPosition, plane_wyckoff_rows};

/// Key of one of the 10 edge crystal form types of the plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum CrystalFormTypeKey {
    /// `single-edge` (1 edge).
    SingleEdge,
    /// `pair-of-parallel-edges` (2 parallel edges).
    PairOfParallelEdges,
    /// `pair-of-edges` (2 non-parallel edges).
    PairOfEdges,
    /// `rhomb` (4 edges).
    Rhomb,
    /// `square` (4 regular edges).
    Square,
    /// `ditetragon` (8 edges).
    Ditetragon,
    /// `trigon` (3 edges).
    Trigon,
    /// `ditrigon` (6 edges).
    Ditrigon,
    /// `hexagon` (6 regular edges).
    Hexagon,
    /// `dihexagon` (12 edges).
    Dihexagon,
}

/// Metadata for a 2D edge crystal form type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CrystalFormType {
    /// English name, e.g. `"Pair of parallel edges"`, `"Ditetragon"`.
    pub name: &'static str,
    /// Number of edges in the form.
    pub edges: usize,
}

/// All 10 crystal form type keys in the order they first occur among plane point groups.
pub const CRYSTAL_FORM_TYPE_KEYS: [CrystalFormTypeKey; 10] = [
    CrystalFormTypeKey::SingleEdge,
    CrystalFormTypeKey::PairOfParallelEdges,
    CrystalFormTypeKey::PairOfEdges,
    CrystalFormTypeKey::Rhomb,
    CrystalFormTypeKey::Square,
    CrystalFormTypeKey::Ditetragon,
    CrystalFormTypeKey::Trigon,
    CrystalFormTypeKey::Ditrigon,
    CrystalFormTypeKey::Hexagon,
    CrystalFormTypeKey::Dihexagon,
];

/// Metadata descriptors matching [`CRYSTAL_FORM_TYPE_KEYS`] in the same order.
pub const CRYSTAL_FORM_TYPES: [CrystalFormType; 10] = [
    CrystalFormType {
        name: "Single edge",
        edges: 1,
    },
    CrystalFormType {
        name: "Pair of parallel edges",
        edges: 2,
    },
    CrystalFormType {
        name: "Pair of edges",
        edges: 2,
    },
    CrystalFormType {
        name: "Rhomb",
        edges: 4,
    },
    CrystalFormType {
        name: "Square",
        edges: 4,
    },
    CrystalFormType {
        name: "Ditetragon",
        edges: 8,
    },
    CrystalFormType {
        name: "Trigon",
        edges: 3,
    },
    CrystalFormType {
        name: "Ditrigon",
        edges: 6,
    },
    CrystalFormType {
        name: "Hexagon",
        edges: 6,
    },
    CrystalFormType {
        name: "Dihexagon",
        edges: 12,
    },
];

impl CrystalFormTypeKey {
    /// Kebab-case key string (`"single-edge"`, `"ditetragon"`, etc.).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SingleEdge => "single-edge",
            Self::PairOfParallelEdges => "pair-of-parallel-edges",
            Self::PairOfEdges => "pair-of-edges",
            Self::Rhomb => "rhomb",
            Self::Square => "square",
            Self::Ditetragon => "ditetragon",
            Self::Trigon => "trigon",
            Self::Ditrigon => "ditrigon",
            Self::Hexagon => "hexagon",
            Self::Dihexagon => "dihexagon",
        }
    }

    /// Returns the static descriptor (`name`, `edges`) for this crystal form type.
    #[must_use]
    pub const fn info(self) -> CrystalFormType {
        CRYSTAL_FORM_TYPES[self as usize]
    }
}

impl fmt::Display for CrystalFormTypeKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Looks up [`CrystalFormType`] metadata for `key`.
#[must_use]
pub const fn crystal_form_type(key: CrystalFormTypeKey) -> CrystalFormType {
    key.info()
}

/// An edge form (crystal form) of a 2D plane point group (ITA Table 3.2.3.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CrystalForm {
    /// Wyckoff letter of the position to which the edges belong.
    pub letter: String,
    /// Number of edges (multiplicity of the position).
    pub multiplicity: usize,
    /// Oriented site-symmetry symbol (edge symmetry).
    pub site_symmetry: String,
    /// `true` for the basic form, `false` for a limiting form.
    pub basic: bool,
    /// Kind of form.
    pub form_type: CrystalFormTypeKey,
    /// Representative first edge in Miller or Bravais–Miller notation (`"h,k"`, `"h,k,i"`, `"1,0"`, `"1,1,-2"`).
    pub miller_indices: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlanePointFormRow {
    pub basic: bool,
    pub form_type: CrystalFormTypeKey,
    pub miller_indices: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlanePointPositionRow {
    pub letter: String,
    pub multiplicity: usize,
    pub site_symmetry: String,
    pub coordinates: Vec<String>,
    pub forms: Vec<PlanePointFormRow>,
    pub site_operations: Vec<usize>,
}

const GENERAL_EDGE: IntVec2 = [5, 2];

const fn edge_image(e: IntVec2, w: IntMat2) -> IntVec2 {
    [
        e[0] * w[0][0] + e[1] * w[1][0],
        e[0] * w[0][1] + e[1] * w[1][1],
    ]
}

fn edge_orbit(e: IntVec2, ops: &[IntMat2]) -> Vec<IntVec2> {
    let mut orb = Vec::new();
    for &w in ops {
        let im = edge_image(e, w);
        if !orb.contains(&im) {
            orb.push(im);
        }
    }
    orb
}

fn edge_stabilizer(e: IntVec2, ops: &[IntMat2]) -> Vec<usize> {
    ops.iter()
        .enumerate()
        .filter_map(|(i, &w)| (edge_image(e, w) == e).then_some(i))
        .collect()
}

fn matrix_order_up_to_6(w: IntMat2) -> usize {
    let mut m = w;
    for k in 1..=6 {
        if m == IDENTITY_MAT2 {
            return k;
        }
        m = mat2_mul_int(m, w).expect("product fits");
    }
    0
}

fn form_type_of_edge(e: IntVec2, ops: &[IntMat2], holohedry: &[IntMat2]) -> CrystalFormTypeKey {
    let orbit = edge_orbit(e, ops);
    let n = orbit.len();
    let regular = holohedry.iter().any(|&w| {
        w[0][0] * w[1][1] - w[0][1] * w[1][0] == 1
            && matrix_order_up_to_6(w) == n
            && orbit.iter().all(|&x| orbit.contains(&edge_image(x, w)))
    });
    match (n, regular) {
        (1, true) => CrystalFormTypeKey::SingleEdge,
        (2, true) => CrystalFormTypeKey::PairOfParallelEdges,
        (2, false) => CrystalFormTypeKey::PairOfEdges,
        (3, true) => CrystalFormTypeKey::Trigon,
        (4, true) => CrystalFormTypeKey::Square,
        (4, false) => CrystalFormTypeKey::Rhomb,
        (6, true) => CrystalFormTypeKey::Hexagon,
        (6, false) => CrystalFormTypeKey::Ditrigon,
        (8, false) => CrystalFormTypeKey::Ditetragon,
        (12, false) => CrystalFormTypeKey::Dihexagon,
        _ => unreachable!("invalid edge form multiplicity {n} (regular={regular})"),
    }
}

fn first_edge(edges: &[IntVec2]) -> IntVec2 {
    edges
        .iter()
        .copied()
        .filter(|e| e[0] >= 0 && e[1] >= 0)
        .max_by_key(|e| e[0])
        .expect("at least one non-negative edge in orbit")
}

fn candidate_edges() -> Vec<IntVec2> {
    let mut out = Vec::new();
    for h in -2_i64..=2 {
        for k in -2_i64..=2 {
            if (h != 0 || k != 0)
                && gcd_u128(u128::from(h.unsigned_abs()), u128::from(k.unsigned_abs())) == 1
            {
                out.push([h, k]);
            }
        }
    }
    out
}

fn limiting_forms_for(
    candidates: &[IntVec2],
    ops: &[IntMat2],
    holohedry: &[IntMat2],
    general_type: CrystalFormTypeKey,
    hexagonal: bool,
) -> Vec<PlanePointFormRow> {
    let mut limiting = Vec::new();
    let mut seen: Vec<IntVec2> = Vec::new();
    for &e in candidates {
        if seen.contains(&e)
            || edge_stabilizer(e, ops).len() != 1
            || edge_stabilizer(e, holohedry).len() == 1
        {
            continue;
        }
        let orbit = edge_orbit(e, ops);
        seen.extend_from_slice(&orbit);
        let t = form_type_of_edge(e, ops, holohedry);
        if t != general_type {
            let fe = first_edge(&orbit);
            limiting.push(PlanePointFormRow {
                basic: false,
                form_type: t,
                miller_indices: format_edge(fe, hexagonal),
            });
        }
    }
    limiting
}

fn format_edge(e: IntVec2, hexagonal: bool) -> String {
    if hexagonal {
        format!("{},{},{}", e[0], e[1], -(e[0] + e[1]))
    } else {
        format!("{},{}", e[0], e[1])
    }
}

fn compute_point_group_position_rows(
    key: PlanePointGroupKey,
    setting: usize,
) -> Vec<PlanePointPositionRow> {
    let ops: Vec<IntMat2> = plane_point_group_operations(key, setting)
        .expect("valid setting")
        .into_iter()
        .map(|op| op.matrix)
        .collect();
    let hol_key = plane_holohedry(plane_point_group_system(key));
    let holohedry: Vec<IntMat2> = plane_point_group_operations(hol_key, 1)
        .expect("valid holohedry")
        .into_iter()
        .map(|op| op.matrix)
        .collect();
    let hexagonal =
        plane_point_group_system(key) == crate::plane::group_data::PlaneSystem::Hexagonal;

    let sym_group = symmorphic_plane_group(key, setting).expect("valid setting");
    let rows = plane_wyckoff_rows(sym_group);
    let lines: Vec<_> = rows[1..]
        .iter()
        .rev()
        .filter(|r| {
            let op = parse_operation2(&r.coordinates[0]).expect("valid wyckoff");
            let has_free = op.matrix.iter().flatten().any(|&x| x != 0);
            has_free && op.translation.iter().all(|v| v.is_zero())
        })
        .collect();

    let letters: Vec<char> = ('a'..='z').collect();
    let general = &rows[0];
    let general_type = form_type_of_edge(GENERAL_EDGE, &ops, &holohedry);
    let candidates = candidate_edges();
    let mut general_forms = vec![PlanePointFormRow {
        basic: true,
        form_type: general_type,
        miller_indices: if hexagonal { "h,k,i" } else { "h,k" }.to_string(),
    }];
    general_forms.extend(limiting_forms_for(
        &candidates,
        &ops,
        &holohedry,
        general_type,
        hexagonal,
    ));

    let general_row = PlanePointPositionRow {
        letter: letters[lines.len()].to_string(),
        multiplicity: general.multiplicity,
        site_symmetry: general.site_symmetry.clone(),
        coordinates: general.coordinates.clone(),
        forms: general_forms,
        site_operations: vec![0],
    };

    let mut special_rows: Vec<PlanePointPositionRow> = lines
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let parsed = parse_operation2(&row.coordinates[0]).expect("valid coord");
            let dir = [
                parsed.matrix[0][0] + parsed.matrix[0][1],
                parsed.matrix[1][0] + parsed.matrix[1][1],
            ];
            let site: Vec<usize> = ops
                .iter()
                .enumerate()
                .filter_map(|(j, &w)| {
                    let img = [
                        w[0][0] * dir[0] + w[0][1] * dir[1],
                        w[1][0] * dir[0] + w[1][1] * dir[1],
                    ];
                    (img == dir).then_some(j)
                })
                .collect();

            let edges: Vec<IntVec2> = candidates
                .iter()
                .copied()
                .filter(|&e| edge_stabilizer(e, &ops) == site)
                .flat_map(|e| edge_orbit(e, &ops))
                .collect();
            let e = first_edge(&edges);
            let t = form_type_of_edge(e, &ops, &holohedry);
            PlanePointPositionRow {
                letter: letters[i].to_string(),
                multiplicity: row.multiplicity,
                site_symmetry: row.site_symmetry.clone(),
                coordinates: row.coordinates.clone(),
                forms: vec![PlanePointFormRow {
                    basic: true,
                    form_type: t,
                    miller_indices: format_edge(e, hexagonal),
                }],
                site_operations: edge_stabilizer(e, &ops),
            }
        })
        .collect();

    special_rows.reverse();
    let mut out = Vec::with_capacity(special_rows.len() + 1);
    out.push(general_row);
    out.extend(special_rows);
    out
}

static PG_POSITIONS_CACHE: [OnceLock<Vec<PlanePointPositionRow>>; 11] = [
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

fn cache_slot(key: PlanePointGroupKey, setting: usize) -> usize {
    if key == PlanePointGroupKey::Pg3M {
        if setting == 1 { 7 } else { 10 }
    } else {
        key as usize
    }
}

pub(crate) fn plane_point_group_position_rows(
    key: PlanePointGroupKey,
    setting: usize,
) -> &'static [PlanePointPositionRow] {
    PG_POSITIONS_CACHE[cache_slot(key, setting)]
        .get_or_init(|| compute_point_group_position_rows(key, setting))
}

pub(crate) fn point_group_wyckoff_positions_raw(
    key: PlanePointGroupKey,
    setting: usize,
) -> Vec<WyckoffPosition> {
    plane_point_group_position_rows(key, setting)
        .iter()
        .map(|r| WyckoffPosition {
            letter: r.letter.clone(),
            multiplicity: r.multiplicity,
            site_symmetry: r.site_symmetry.clone(),
            coordinates: r.coordinates.clone(),
            miller_indices: Some(r.forms[0].miller_indices.clone()),
            site_symmetry_operations: r.site_operations.clone(),
        })
        .collect()
}

pub(crate) fn crystal_forms_raw(key: PlanePointGroupKey, setting: usize) -> Vec<CrystalForm> {
    plane_point_group_position_rows(key, setting)
        .iter()
        .flat_map(|r| {
            r.forms.iter().map(move |f| CrystalForm {
                letter: r.letter.clone(),
                multiplicity: r.multiplicity,
                site_symmetry: r.site_symmetry.clone(),
                basic: f.basic,
                form_type: f.form_type,
                miller_indices: f.miller_indices.clone(),
            })
        })
        .collect()
}

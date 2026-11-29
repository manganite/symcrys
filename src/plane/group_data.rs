//! Static plane-group generator data, symmetry directions, and cached group generation.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::OnceLock;

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::plane::affine::{
    ExactOperation2, IDENTITY_MAT2, IntVec2, MAX_PLANE_COSETS, closure2, compose2,
    cosets_by_generators2, det2_int, parse_operation2, parse_rational_str, reduce_mod_lattice2,
    rotation_order2, trace2_int,
};
use crate::plane::keys::{
    PLANE_GROUP_KEYS, PLANE_POINT_GROUP_KEYS, PlaneGroupKey, PlanePointGroupKey,
};
use crate::rational::Rational;

/// Crystal system of a plane group or plane point group (ITA Table 2.1.1.1, p. 143).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum PlaneSystem {
    /// Oblique (monoclinic in 2D): no fixed angle restriction (`p1`, `p2`).
    Oblique,
    /// Rectangular (orthorhombic in 2D): `gamma = 90 deg`.
    Rectangular,
    /// Square (tetragonal in 2D): `a = b`, `gamma = 90 deg`.
    Square,
    /// Hexagonal in 2D: `a = b`, `gamma = 120 deg`.
    Hexagonal,
}

/// All four crystal systems of the plane, in ITA order.
pub const PLANE_SYSTEMS: [PlaneSystem; 4] = [
    PlaneSystem::Oblique,
    PlaneSystem::Rectangular,
    PlaneSystem::Square,
    PlaneSystem::Hexagonal,
];

impl PlaneSystem {
    /// Lowercase name (`"oblique"`, `"rectangular"`, `"square"`, `"hexagonal"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Oblique => "oblique",
            Self::Rectangular => "rectangular",
            Self::Square => "square",
            Self::Hexagonal => "hexagonal",
        }
    }
}

impl fmt::Display for PlaneSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Linear inequality `a*x + b*y <= c` in the lattice basis (`[a, b, c]`).
pub(crate) type Inequality = [i64; 3];

/// Static printed data for one of the 17 plane groups (ITA Chapter 2.2, pp. 176–192).
pub(crate) struct PlaneGroupDataEntry {
    pub asymmetric_unit: &'static [Inequality],
    pub centring: &'static [&'static str],
    pub generators: &'static [&'static str],
}

pub(crate) const PLANE_GROUP_DATA: [PlaneGroupDataEntry; 17] = [
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [1, 0, 1], [0, -1, 0], [0, 1, 1]],
        centring: &[],
        generators: &[],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 1, 1]],
        centring: &[],
        generators: &["-x,-y"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 1, 1]],
        centring: &[],
        generators: &["-x,y"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 1, 1]],
        centring: &[],
        generators: &["-x,y+1/2"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1]],
        centring: &["1/2,1/2"],
        generators: &["-x,y"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1]],
        centring: &[],
        generators: &["-x,-y", "-x,y"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [4, 0, 1], [0, -1, 0], [0, 1, 1]],
        centring: &[],
        generators: &["-x,-y", "-x+1/2,y"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1]],
        centring: &[],
        generators: &["-x,-y", "-x+1/2,y+1/2"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [4, 0, 1], [0, -1, 0], [0, 2, 1]],
        centring: &["1/2,1/2"],
        generators: &["-x,-y", "-x,y"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1]],
        centring: &[],
        generators: &["-x,-y", "-y,x"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1], [1, -1, 0]],
        centring: &[],
        generators: &["-x,-y", "-y,x", "-x,y"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[[-1, 0, 0], [2, 0, 1], [0, -1, 0], [0, 2, 1], [2, 2, 1]],
        centring: &[],
        generators: &["-x,-y", "-y,x", "-x+1/2,y+1/2"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[
            [-1, 0, 0],
            [3, 0, 2],
            [0, -1, 0],
            [0, 3, 2],
            [2, -1, 1],
            [1, 1, 1],
            [-1, 2, 1],
        ],
        centring: &[],
        generators: &["-y,x-y"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[
            [-1, 0, 0],
            [3, 0, 2],
            [0, -1, 0],
            [0, 3, 2],
            [1, -2, 0],
            [1, 1, 1],
            [-2, 1, 0],
        ],
        centring: &[],
        generators: &["-y,x-y", "-y,-x"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[
            [-1, 0, 0],
            [3, 0, 2],
            [0, -1, 0],
            [0, 2, 1],
            [2, -1, 1],
            [1, 1, 1],
            [-1, 1, 0],
        ],
        centring: &[],
        generators: &["-y,x-y", "y,x"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[
            [-1, 0, 0],
            [3, 0, 2],
            [0, -1, 0],
            [0, 2, 1],
            [2, -1, 1],
            [1, 1, 1],
            [-1, 1, 0],
        ],
        centring: &[],
        generators: &["-y,x-y", "-x,-y"],
    },
    PlaneGroupDataEntry {
        asymmetric_unit: &[
            [-1, 0, 0],
            [3, 0, 2],
            [0, -1, 0],
            [0, 3, 1],
            [2, -1, 1],
            [-1, 2, 0],
        ],
        centring: &[],
        generators: &["-y,x-y", "-x,-y", "-y,-x"],
    },
];

#[must_use]
pub(crate) const fn plane_group_entry(key: PlaneGroupKey) -> &'static PlaneGroupDataEntry {
    &PLANE_GROUP_DATA[key.number() - 1]
}

/// Symmetry direction sets after the rotation point (ITA Table 2.1.3.1, p. 151).
#[must_use]
pub(crate) const fn plane_symmetry_directions(
    system: PlaneSystem,
) -> &'static [&'static [IntVec2]] {
    match system {
        PlaneSystem::Oblique => &[],
        PlaneSystem::Rectangular => &[&[[1, 0]], &[[0, 1]]],
        PlaneSystem::Square => &[&[[1, 0], [0, 1]], &[[1, -1], [1, 1]]],
        PlaneSystem::Hexagonal => &[&[[1, 0], [0, 1], [-1, -1]], &[[1, -1], [1, 2], [-2, -1]]],
    }
}

pub(crate) fn centring_translations_rational(entry: &PlaneGroupDataEntry) -> Vec<[Rational; 2]> {
    entry
        .centring
        .iter()
        .map(|s| {
            let (x, y) = s.split_once(',').expect("valid centring string");
            [
                parse_rational_str(x).expect("valid rational"),
                parse_rational_str(y).expect("valid rational"),
            ]
        })
        .collect()
}

pub(crate) fn centring_operations(entry: &PlaneGroupDataEntry) -> Vec<ExactOperation2> {
    let mut out = vec![ExactOperation2::translation_only([
        Rational::ZERO,
        Rational::ZERO,
    ])];
    for t in centring_translations_rational(entry) {
        out.push(ExactOperation2::translation_only(t));
    }
    out
}

pub(crate) fn plane_group_generators(key: PlaneGroupKey) -> Vec<ExactOperation2> {
    let entry = plane_group_entry(key);
    let mut gens: Vec<ExactOperation2> = centring_operations(entry).into_iter().skip(1).collect();
    for g in entry.generators {
        gens.push(parse_operation2(g).expect("valid generator triplet"));
    }
    gens
}

fn build_plane_group_operations(key: PlaneGroupKey) -> Vec<ExactOperation2> {
    let entry = plane_group_entry(key);
    let gens: Vec<ExactOperation2> = entry
        .generators
        .iter()
        .map(|g| parse_operation2(g).expect("valid generator triplet"))
        .collect();
    let general = cosets_by_generators2(&gens, 12).expect("valid ITC plane group generators");
    let centrings = centring_operations(entry);
    let mut ops = Vec::with_capacity(general.len() * centrings.len());
    for t in centrings {
        for &op in &general {
            let composed = compose2(t, op).expect("valid coset composition");
            ops.push(reduce_mod_lattice2(composed));
        }
    }
    // Self-check closure equivalence with closure2(generators).
    let generated =
        closure2(&plane_group_generators(key), MAX_PLANE_COSETS).expect("valid closure");
    assert_eq!(generated.len(), ops.len(), "coset count mismatch for {key}");
    ops
}

static PLANE_OPS_CACHE: [OnceLock<Vec<ExactOperation2>>; 17] = [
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

pub(crate) fn plane_group_operations(key: PlaneGroupKey) -> &'static [ExactOperation2] {
    PLANE_OPS_CACHE[key.number() - 1].get_or_init(|| build_plane_group_operations(key))
}

#[must_use]
pub(crate) const fn lattice_letter(entry: &PlaneGroupDataEntry) -> char {
    if entry.centring.is_empty() { 'p' } else { 'c' }
}

fn rotations_and_reflections(key: PlaneGroupKey) -> (u8, bool) {
    let ops = plane_group_operations(key);
    let mut max_n = 1_u8;
    let mut reflections = false;
    for &op in ops {
        let det = det2_int(op.matrix).expect("unimodular matrix");
        if det == 1 {
            let n = rotation_order2(trace2_int(op.matrix).expect("trace fits"))
                .expect("crystallographic rotation");
            max_n = max_n.max(n);
        } else {
            reflections = true;
        }
    }
    (max_n, reflections)
}

#[must_use]
pub(crate) fn plane_group_system(key: PlaneGroupKey) -> PlaneSystem {
    let (n, reflections) = rotations_and_reflections(key);
    match n {
        3 | 6 => PlaneSystem::Hexagonal,
        4 => PlaneSystem::Square,
        _ if reflections => PlaneSystem::Rectangular,
        _ => PlaneSystem::Oblique,
    }
}

fn direction_character(ops: &[ExactOperation2], set: &[IntVec2]) -> char {
    let parallel = |a: IntVec2, b: IntVec2| a[0] * b[1] - a[1] * b[0] == 0;
    let mut glide = false;
    for &op in ops {
        if det2_int(op.matrix).expect("det fits") != -1 {
            continue;
        }
        let w = op.matrix;
        let normal = if w[0][0] - 1 != 0 || w[1][0] != 0 {
            [w[0][0] - 1, w[1][0]]
        } else {
            [w[0][1], w[1][1] - 1]
        };
        if !set.iter().any(|&d| parallel(normal, d)) {
            continue;
        }
        let ww = [
            Rational::from_int(w[0][0])
                .checked_mul(op.translation[0])
                .and_then(|a| {
                    a.checked_add(
                        Rational::from_int(w[0][1])
                            .checked_mul(op.translation[1])
                            .expect("mul fits"),
                    )
                })
                .expect("add fits"),
            Rational::from_int(w[1][0])
                .checked_mul(op.translation[0])
                .and_then(|a| {
                    a.checked_add(
                        Rational::from_int(w[1][1])
                            .checked_mul(op.translation[1])
                            .expect("mul fits"),
                    )
                })
                .expect("add fits"),
        ];
        let half = Rational::new(1, 2).expect("1/2 valid");
        let g = [
            op.translation[0]
                .checked_add(ww[0])
                .and_then(|s| s.checked_mul(half))
                .expect("glide x fits"),
            op.translation[1]
                .checked_add(ww[1])
                .and_then(|s| s.checked_mul(half))
                .expect("glide y fits"),
        ];
        let is_mirror = [[0_i64, 0], [1, 0], [0, 1], [1, 1]].iter().any(|&r| {
            (0..2).all(|i| {
                let shift =
                    Rational::new(r[i] + w[i][0] * r[0] + w[i][1] * r[1], 2).expect("half int");
                g[i].checked_add(shift).expect("add fits").is_integer()
            })
        });
        if is_mirror {
            return 'm';
        }
        glide = true;
    }
    if glide { 'g' } else { '1' }
}

/// Compact full Hermann–Mauguin symbol of a plane group (e.g. `"p1m1"` for `pm`, `"p2mg"` for `p2mg`).
#[must_use]
pub(crate) fn plane_group_full_symbol(key: PlaneGroupKey) -> String {
    let entry = plane_group_entry(key);
    let ops = plane_group_operations(key);
    let system = plane_group_system(key);
    let chars: Vec<char> = plane_symmetry_directions(system)
        .iter()
        .map(|set| direction_character(ops, set))
        .collect();
    let (n, _) = rotations_and_reflections(key);
    let show_chars = system == PlaneSystem::Rectangular || chars.iter().any(|&c| c != '1');
    let mut out = format!("{}{}", lattice_letter(entry), n);
    if show_chars {
        for ch in chars {
            out.push(ch);
        }
    }
    out
}

/// Symmorphic plane groups providing the linear parts of each plane point group and setting.
#[must_use]
pub(crate) const fn symmorphic_plane_groups(key: PlanePointGroupKey) -> &'static [PlaneGroupKey] {
    match key {
        PlanePointGroupKey::Pg1 => &[PlaneGroupKey::P1],
        PlanePointGroupKey::Pg2 => &[PlaneGroupKey::P2],
        PlanePointGroupKey::PgM => &[PlaneGroupKey::Pm],
        PlanePointGroupKey::Pg2Mm => &[PlaneGroupKey::P2mm],
        PlanePointGroupKey::Pg4 => &[PlaneGroupKey::P4],
        PlanePointGroupKey::Pg4Mm => &[PlaneGroupKey::P4mm],
        PlanePointGroupKey::Pg3 => &[PlaneGroupKey::P3],
        PlanePointGroupKey::Pg3M => &[PlaneGroupKey::P3m1, PlaneGroupKey::P31m],
        PlanePointGroupKey::Pg6 => &[PlaneGroupKey::P6],
        PlanePointGroupKey::Pg6Mm => &[PlaneGroupKey::P6mm],
    }
}

pub(crate) fn symmorphic_plane_group(
    key: PlanePointGroupKey,
    setting: usize,
) -> Result<PlaneGroupKey> {
    let list = symmorphic_plane_groups(key);
    if setting < 1 || setting > list.len() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidSetting,
            format!("The plane point group {key} has no setting {setting}"),
        ));
    }
    Ok(list[setting - 1])
}

#[must_use]
pub(crate) const fn plane_point_group_setting_count(key: PlanePointGroupKey) -> usize {
    symmorphic_plane_groups(key).len()
}

pub(crate) fn plane_point_group_symbol(key: PlanePointGroupKey, setting: usize) -> Result<String> {
    let sym_group = symmorphic_plane_group(key, setting)?;
    if key == PlanePointGroupKey::Pg3M {
        let full = plane_group_full_symbol(sym_group);
        Ok(full[1..].to_string())
    } else {
        Ok(key.as_str().to_string())
    }
}

#[must_use]
pub(crate) fn plane_point_group_system(key: PlanePointGroupKey) -> PlaneSystem {
    plane_group_system(symmorphic_plane_groups(key)[0])
}

#[must_use]
const fn linear_op(op: ExactOperation2) -> ExactOperation2 {
    ExactOperation2 {
        matrix: op.matrix,
        translation: [Rational::ZERO, Rational::ZERO],
    }
}

pub(crate) fn plane_point_group_operations(
    key: PlanePointGroupKey,
    setting: usize,
) -> Result<Vec<ExactOperation2>> {
    let group = symmorphic_plane_group(key, setting)?;
    Ok(plane_group_operations(group)
        .iter()
        .copied()
        .map(linear_op)
        .collect())
}

pub(crate) fn plane_point_group_generators(
    key: PlanePointGroupKey,
    setting: usize,
) -> Result<Vec<ExactOperation2>> {
    let group = symmorphic_plane_group(key, setting)?;
    Ok(plane_group_generators(group)
        .into_iter()
        .filter(|op| op.matrix != IDENTITY_MAT2)
        .map(linear_op)
        .collect())
}

fn linear_set(ops: &[ExactOperation2]) -> BTreeSet<[[i64; 2]; 2]> {
    ops.iter().map(|op| op.matrix).collect()
}

pub(crate) fn point_group_of_linear_parts(ops: &[ExactOperation2]) -> (PlanePointGroupKey, usize) {
    let wanted = linear_set(ops);
    for k in PLANE_POINT_GROUP_KEYS {
        for (i, &sym_group) in symmorphic_plane_groups(k).iter().enumerate() {
            if linear_set(plane_group_operations(sym_group)) == wanted {
                return (k, i + 1);
            }
        }
    }
    unreachable!("every crystallographic 2D linear group matches one of the 10 plane point groups");
}

#[must_use]
pub(crate) fn plane_point_group_of(group: PlaneGroupKey) -> (PlanePointGroupKey, usize) {
    for k in PLANE_POINT_GROUP_KEYS {
        for (i, &sym_group) in symmorphic_plane_groups(k).iter().enumerate() {
            if sym_group == group {
                return (k, i + 1);
            }
        }
    }
    point_group_of_linear_parts(plane_group_operations(group))
}

#[must_use]
pub(crate) fn plane_group_patterson(group: PlaneGroupKey) -> PlaneGroupKey {
    let twofold = ExactOperation2 {
        matrix: [[-1, 0], [0, -1]],
        translation: [Rational::ZERO, Rational::ZERO],
    };
    let ops = plane_group_operations(group);
    let mut with_centre = ops.to_vec();
    for &op in ops {
        with_centre.push(compose2(twofold, op).expect("valid inversion product"));
    }
    let (laue, _) = point_group_of_linear_parts(&with_centre);
    let letter = lattice_letter(plane_group_entry(group));
    if letter == 'p' {
        return symmorphic_plane_groups(laue)[0];
    }
    PLANE_GROUP_KEYS
        .iter()
        .copied()
        .find(|&k| {
            lattice_letter(plane_group_entry(k)) == letter
                && plane_point_group_of(k).0 == laue
                && !plane_group_full_symbol(k).contains('g')
        })
        .expect("every centred plane group has a centred symmorphic Patterson symmetry")
}

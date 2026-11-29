//! Computed Wyckoff positions of the 32 crystal classes for directions / face normals.

use std::collections::{BTreeMap, HashSet};

use crate::error::Result;
use crate::integers::{echelon_vec3, gcd_u128, nullspace_vec3};
use crate::lattice::{CrystalFamily, crystal_family};
use crate::linalg::{INT_IDENTITY, IntMat3, IntVec3};
use crate::point_groups::class_data::{
    class_data, class_setting_data, setting_lattice_operations, setting_symmetry_directions,
};
use crate::point_groups::class_symbols::class_setting_symbols;
use crate::point_groups::keys::PointGroupKey;

/// Computed Wyckoff row: `(letter, multiplicity, oriented_site_symmetry, coordinates, miller_indices)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WyckoffRow {
    pub letter: String,
    pub multiplicity: usize,
    pub site_symmetry: String,
    pub coordinates: Vec<String>,
    pub miller_indices: String,
}

fn letter_order(short_symbol: &str) -> &'static [&'static str] {
    match short_symbol {
        "222" => &["2..", ".2.", "..2"],
        "mm2" | "-6m2" => &[".m.", "m.."],
        "mmm" => &["2mm", "m2m", "mm2", "m..", ".m.", "..m"],
        "422" => &["..2", ".2."],
        "4mm" | "6mm" => &["..m", ".m."],
        "4/mmm" => &["m.m2", "m2m.", "m..", "..m", ".m."],
        "622" => &[".2.", "..2"],
        "-62m" => &["..m", "m.."],
        "6/mmm" => &["m2m", "mm2", "..m", ".m.", "m.."],
        "m-3m" => &["m..", "..m"],
        _ => &[],
    }
}

fn first_point_exceptions(short_symbol: &str) -> &'static [&'static str] {
    match short_symbol {
        "32" | "-3m" => &["x,-x,0"],
        "6/mmm" => &["x,2x,0", "x,2x,z"],
        "m-3" => &["0,y,z"],
        "432" => &["0,y,y"],
        "-43m" => &["x,x,z"],
        "m-3m" => &["0,y,y", "0,y,z", "x,x,z"],
        _ => &[],
    }
}

fn first_face_exceptions(short_symbol: &str) -> &'static [&'static str] {
    match short_symbol {
        "32" | "-3m" => &["0,1,-1"],
        _ => &[],
    }
}

#[must_use]
pub(crate) fn int_apply(w: IntMat3, v: IntVec3) -> IntVec3 {
    [
        w[0][0] * v[0] + w[0][1] * v[1] + w[0][2] * v[2],
        w[1][0] * v[0] + w[1][1] * v[1] + w[1][2] * v[2],
        w[2][0] * v[0] + w[2][1] * v[1] + w[2][2] * v[2],
    ]
}

/// Computes `h · W` (the face transformed by transpose; over a group gives the same set as `h · W^-1`).
#[must_use]
pub(crate) fn apply_to_face(w: IntMat3, h: IntVec3) -> IntVec3 {
    [
        h[0] * w[0][0] + h[1] * w[1][0] + h[2] * w[2][0],
        h[0] * w[0][1] + h[1] * w[1][1] + h[2] * w[2][1],
        h[0] * w[0][2] + h[1] * w[1][2] + h[2] * w[2][2],
    ]
}

#[must_use]
pub(crate) fn echelon_basis(vectors: &[IntVec3]) -> Vec<IntVec3> {
    echelon_vec3(vectors).0
}

fn minus_identity(w: IntMat3) -> [IntVec3; 3] {
    [
        [w[0][0] - 1, w[0][1], w[0][2]],
        [w[1][0], w[1][1] - 1, w[1][2]],
        [w[2][0], w[2][1], w[2][2] - 1],
    ]
}

fn transpose_minus_identity(w: IntMat3) -> [IntVec3; 3] {
    [
        [w[0][0] - 1, w[1][0], w[2][0]],
        [w[0][1], w[1][1] - 1, w[2][1]],
        [w[0][2], w[1][2], w[2][2] - 1],
    ]
}

fn stabiliser(ops: &[IntMat3], basis: &[IntVec3]) -> Vec<usize> {
    ops.iter()
        .enumerate()
        .filter_map(|(i, &w)| basis.iter().all(|&v| int_apply(w, v) == v).then_some(i))
        .collect()
}

pub(crate) fn point_rank(vectors: &[IntVec3]) -> Vec<i64> {
    let (rows, pivots) = echelon_vec3(vectors);
    let max_abs = rows
        .iter()
        .flat_map(|r| r.iter())
        .map(|x| x.abs())
        .max()
        .unwrap_or(0);
    #[allow(clippy::cast_possible_wrap)]
    let negs = rows
        .iter()
        .flat_map(|r| r.iter())
        .filter(|&&x| x < 0)
        .count() as i64;
    #[allow(clippy::cast_possible_wrap)]
    let nonzeros = rows
        .iter()
        .flat_map(|r| r.iter())
        .filter(|&&x| x != 0)
        .count() as i64;
    let mut out = vec![max_abs, negs, nonzeros];
    #[allow(clippy::cast_possible_wrap)]
    for p in pivots {
        out.push(p as i64);
    }
    for row in rows {
        for x in row {
            out.push(-x);
        }
    }
    out
}

pub(crate) fn face_rank(vectors: &[IntVec3]) -> Vec<i64> {
    let (rows, _) = echelon_vec3(vectors);
    let max_abs = rows
        .iter()
        .flat_map(|r| r.iter())
        .map(|x| x.abs())
        .max()
        .unwrap_or(0);
    let mut out = vec![max_abs];
    for row in rows {
        for x in row {
            out.push(-x);
        }
    }
    out
}

fn parse_coeff(term: &str, letter: char) -> i64 {
    let mut best = 0_i64;
    let mut sign = 1_i64;
    let mut digits = String::new();
    let mut seen_sign = false;
    for ch in term.chars() {
        match ch {
            '+' => {
                sign = 1;
                digits.clear();
                seen_sign = true;
            }
            '-' => {
                sign = -1;
                digits.clear();
                seen_sign = true;
            }
            c if c.is_ascii_digit() => digits.push(c),
            c if c == letter => {
                let mag: i64 = if digits.is_empty() {
                    1
                } else {
                    digits.parse().expect("valid coefficient")
                };
                best = sign * mag;
                digits.clear();
                seen_sign = false;
            }
            _ => {
                if seen_sign || !digits.is_empty() {
                    digits.clear();
                    sign = 1;
                    seen_sign = false;
                }
            }
        }
    }
    best
}

pub(crate) fn pattern_span(pattern: &str, letters: [char; 3]) -> Vec<IntVec3> {
    let parts: Vec<&str> = pattern.split(',').collect();
    if !pattern.chars().any(|c| c.is_ascii_lowercase()) {
        return vec![[
            parts[0].trim().parse().expect("valid int"),
            parts[1].trim().parse().expect("valid int"),
            parts[2].trim().parse().expect("valid int"),
        ]];
    }
    letters
        .into_iter()
        .map(|ch| {
            [
                parse_coeff(parts[0], ch),
                parse_coeff(parts[1], ch),
                parse_coeff(parts[2], ch),
            ]
        })
        .filter(|v| *v != [0, 0, 0])
        .collect()
}

pub(crate) fn subspace_orbit<F>(ops: &[IntMat3], basis: &[IntVec3], image: F) -> Vec<Vec<IntVec3>>
where
    F: Fn(IntMat3, IntVec3) -> IntVec3,
{
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for &w in ops {
        let im: Vec<IntVec3> = basis.iter().map(|&v| image(w, v)).collect();
        let red = echelon_basis(&im);
        if seen.insert(red.clone()) {
            out.push(red);
        }
    }
    out
}

fn coordinate_matrix(basis: &[IntVec3]) -> IntMat3 {
    let (rows, pivots) = echelon_vec3(basis);
    let mut m = [[0_i64; 3]; 3];
    for (r, row) in rows.iter().enumerate() {
        for (i, &val) in row.iter().enumerate() {
            m[i][pivots[r]] = val;
        }
    }
    m
}

fn format_triplet(m: IntMat3) -> String {
    let names = ['x', 'y', 'z'];
    m.iter()
        .map(|row| {
            let mut s = String::new();
            for (j, &c) in row.iter().enumerate() {
                if c == 0 {
                    continue;
                }
                let mag = if c.abs() == 1 {
                    names[j].to_string()
                } else {
                    format!("{}{}", c.abs(), names[j])
                };
                if c < 0 {
                    s.push('-');
                    s.push_str(&mag);
                } else if s.is_empty() {
                    s.push_str(&mag);
                } else {
                    s.push('+');
                    s.push_str(&mag);
                }
            }
            if s.is_empty() { "0".to_string() } else { s }
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub(crate) fn format_face(basis: &[IntVec3], bravais_miller: bool) -> String {
    let (rows, pivots) = echelon_vec3(basis);
    let names = ['h', 'k', 'l'];
    let single = rows.len() == 1;
    let components: Vec<Vec<i64>> = (0..3)
        .map(|j| rows.iter().map(|row| row[j]).collect())
        .collect();

    let format_comp = |coeffs: &[i64]| -> String {
        if single {
            return coeffs[0].to_string();
        }
        let mut terms: Vec<(i64, char)> = coeffs
            .iter()
            .enumerate()
            .filter_map(|(r, &c)| (c != 0).then_some((c, names[pivots[r]])))
            .collect();
        terms.sort_by_key(|&(c, _)| i32::from(c <= 0));
        let mut s = String::new();
        for (c, name) in terms {
            let mag = if c.abs() == 1 {
                name.to_string()
            } else {
                format!("{}{}", c.abs(), name)
            };
            if c < 0 {
                s.push('-');
                s.push_str(&mag);
            } else if s.is_empty() {
                s.push_str(&mag);
            } else {
                s.push('+');
                s.push_str(&mag);
            }
        }
        if s.is_empty() { "0".to_string() } else { s }
    };

    let out: Vec<String> = components.iter().map(|c| format_comp(c)).collect();
    if !bravais_miller {
        return out.join(",");
    }
    let i_coeffs: Vec<i64> = components[0]
        .iter()
        .zip(&components[1])
        .map(|(&c0, &c1)| -(c0 + c1))
        .collect();
    let both = !single
        && pivots.len() >= 2
        && pivots[0] == 0
        && pivots[1] == 1
        && i_coeffs[0] == -1
        && i_coeffs[1] == -1
        && i_coeffs[2..].iter().all(|&c| c == 0);
    let i_str = if both {
        "i".to_string()
    } else {
        format_comp(&i_coeffs)
    };
    format!("{},{},{},{}", out[0], out[1], i_str, out[2])
}

fn int_det(w: IntMat3) -> i64 {
    w[0][0] * (w[1][1] * w[2][2] - w[1][2] * w[2][1])
        - w[0][1] * (w[1][0] * w[2][2] - w[1][2] * w[2][0])
        + w[0][2] * (w[1][0] * w[2][1] - w[1][1] * w[2][0])
}

fn direction_character(site: &[IntMat3], d: IntVec3) -> String {
    let n = site
        .iter()
        .filter(|&&w| int_det(w) == 1 && int_apply(w, d) == d)
        .count();
    if n >= 2 {
        return n.to_string();
    }
    let neg_d = [-d[0], -d[1], -d[2]];
    if site
        .iter()
        .any(|&w| int_det(w) == -1 && int_apply(w, d) == neg_d)
    {
        return "m".to_string();
    }
    String::new()
}

fn oriented_symbol(key: PointGroupKey, setting: usize, site: &[IntMat3]) -> Result<String> {
    if site.len() == 1 {
        return Ok("1".to_string());
    }
    if crystal_family(class_data(key).crystal_system) == CrystalFamily::Monoclinic {
        let non_id = site
            .iter()
            .copied()
            .find(|&x| x != INT_IDENTITY)
            .expect("non-trivial monoclinic site");
        let tr = non_id[0][0] + non_id[1][1] + non_id[2][2];
        return Ok(if tr == -1 { "2" } else { "m" }.to_string());
    }
    let dirs = setting_symmetry_directions(key, setting)?;
    let out = dirs
        .iter()
        .map(|set| {
            let mut seen: Vec<IntVec3> = Vec::new();
            let mut chars = String::new();
            for &d in *set {
                let d_key = echelon_basis(&[d]);
                if seen.iter().any(|&x| echelon_basis(&[x]) == d_key) {
                    continue;
                }
                for &w in site {
                    seen.push(int_apply(w, d));
                }
                chars.push_str(&direction_character(site, d));
            }
            if chars.is_empty() {
                ".".to_string()
            } else {
                chars
            }
        })
        .collect::<String>();
    Ok(out)
}

struct SpecialSubspace {
    dimension: usize,
    multiplicity: usize,
    orbit: Vec<Vec<IntVec3>>,
}

fn special_positions(ops: &[IntMat3]) -> Vec<SpecialSubspace> {
    let mut candidates: BTreeMap<Vec<IntVec3>, Vec<IntVec3>> = BTreeMap::new();
    let add_candidate = |candidates: &mut BTreeMap<Vec<IntVec3>, Vec<IntVec3>>,
                         equations: Vec<IntVec3>| {
        let basis = nullspace_vec3(&equations);
        if basis.is_empty() || basis.len() == 3 {
            return;
        }
        let key = echelon_basis(&basis);
        candidates.entry(key).or_insert(equations);
    };

    for &w in ops {
        add_candidate(&mut candidates, minus_identity(w).to_vec());
    }
    loop {
        let before = candidates.len();
        let eqs: Vec<Vec<IntVec3>> = candidates.values().cloned().collect();
        for i in 0..eqs.len() {
            for j in (i + 1)..eqs.len() {
                let mut combined = eqs[i].clone();
                combined.extend_from_slice(&eqs[j]);
                add_candidate(&mut candidates, combined);
            }
        }
        if candidates.len() == before {
            break;
        }
    }

    let mut positions = Vec::new();
    let mut done = HashSet::new();
    for (k, _) in candidates {
        if done.contains(&k) {
            continue;
        }
        let stab = stabiliser(ops, &k);
        let fixed_eqs: Vec<IntVec3> = stab.iter().flat_map(|&i| minus_identity(ops[i])).collect();
        if echelon_basis(&nullspace_vec3(&fixed_eqs)) != k {
            continue;
        }
        let o = subspace_orbit(ops, &k, int_apply);
        for v in &o {
            done.insert(v.clone());
        }
        positions.push(SpecialSubspace {
            dimension: k.len(),
            multiplicity: ops.len() / stab.len(),
            orbit: o,
        });
    }
    positions
}

struct SpecialRow {
    multiplicity: usize,
    dimension: usize,
    site_symmetry: String,
    coordinates: Vec<String>,
    face: String,
    first: Vec<IntVec3>,
    orbit: Vec<Vec<IntVec3>>,
}

fn special_rows(key: PointGroupKey, setting: usize) -> Result<Vec<SpecialRow>> {
    let data = class_setting_data(key, setting)?;
    let short = class_setting_symbols(key, setting)?.short;
    let ops = setting_lattice_operations(key, setting)?;
    let hex_family = crystal_family(class_data(key).crystal_system) == CrystalFamily::Hexagonal;
    let bravais_miller =
        hex_family && data.axes != Some(crate::cell_transformation::LatticeAxes::Rhombohedral);

    let pt_exc: Vec<Vec<IntVec3>> = first_point_exceptions(&short)
        .iter()
        .map(|p| echelon_basis(&pattern_span(p, ['x', 'y', 'z'])))
        .collect();
    let fc_exc: Vec<Vec<IntVec3>> = first_face_exceptions(&short)
        .iter()
        .map(|p| echelon_basis(&pattern_span(p, ['h', 'k', 'l'])))
        .collect();

    let mut rows = Vec::new();
    for pos in special_positions(&ops) {
        let first = pos
            .orbit
            .iter()
            .find(|v| pt_exc.contains(v))
            .cloned()
            .unwrap_or_else(|| {
                let mut sorted = pos.orbit.clone();
                sorted.sort_by_key(|v| point_rank(v));
                sorted.into_iter().next().expect("non-empty orbit")
            });

        let m = coordinate_matrix(&first);
        let mut coordinates = Vec::new();
        for &w in &ops {
            let mut prod = [[0_i64; 3]; 3];
            for (r, row) in w.iter().enumerate() {
                for j in 0..3 {
                    prod[r][j] = row[0] * m[0][j] + row[1] * m[1][j] + row[2] * m[2][j];
                }
            }
            let t = format_triplet(prod);
            if !coordinates.contains(&t) {
                coordinates.push(t);
            }
        }

        let stab = stabiliser(&ops, &first);
        let site: Vec<IntMat3> = stab.iter().map(|&i| ops[i]).collect();
        let face_eqs: Vec<IntVec3> = site
            .iter()
            .flat_map(|&w| transpose_minus_identity(w))
            .collect();
        let mut face = nullspace_vec3(&face_eqs);
        if hex_family {
            let faces = subspace_orbit(&ops, &face, apply_to_face);
            face = faces
                .iter()
                .find(|f| fc_exc.contains(f))
                .cloned()
                .unwrap_or_else(|| {
                    let mut sorted = faces;
                    sorted.sort_by_key(|f| face_rank(f));
                    sorted.into_iter().next().expect("non-empty face orbit")
                });
        }

        rows.push(SpecialRow {
            multiplicity: pos.multiplicity,
            dimension: pos.dimension,
            site_symmetry: oriented_symbol(key, setting, &site)?,
            coordinates,
            face: format_face(&face, bravais_miller),
            first,
            orbit: pos.orbit,
        });
    }

    if let Some((from_idx, from_basis)) = data.from {
        let printed = special_rows(key, from_idx)?;
        rows.sort_by_key(|r| {
            let carried: HashSet<Vec<IntVec3>> = r
                .orbit
                .iter()
                .map(|v| {
                    let mapped: Vec<IntVec3> =
                        v.iter().map(|&x| int_apply(from_basis, x)).collect();
                    echelon_basis(&mapped)
                })
                .collect();
            let tie = printed
                .iter()
                .position(|p| carried.contains(&p.first))
                .unwrap_or(usize::MAX);
            (r.multiplicity, r.dimension, tie)
        });
    } else {
        let order = letter_order(&short);
        rows.sort_by_key(|r| {
            let tie = order
                .iter()
                .position(|&s| s == r.site_symmetry)
                .unwrap_or(usize::MAX);
            (r.multiplicity, r.dimension, tie)
        });
    }

    Ok(rows)
}

pub(crate) fn computed_wyckoff_rows(key: PointGroupKey, setting: usize) -> Result<Vec<WyckoffRow>> {
    let ops = setting_lattice_operations(key, setting)?;
    let bravais_miller = crystal_family(class_data(key).crystal_system) == CrystalFamily::Hexagonal
        && class_setting_data(key, setting)?.axes
            != Some(crate::cell_transformation::LatticeAxes::Rhombohedral);
    let rows = special_rows(key, setting)?;
    let letters: Vec<char> = "abcdefghijklmnopqrstuvwxyz".chars().collect();
    let general = WyckoffRow {
        letter: letters[rows.len()].to_string(),
        multiplicity: ops.len(),
        site_symmetry: "1".to_string(),
        coordinates: ops.iter().map(|&w| format_triplet(w)).collect(),
        miller_indices: if bravais_miller {
            "h,k,i,l".to_string()
        } else {
            "h,k,l".to_string()
        },
    };
    let mut out = vec![general];
    for (i, r) in rows.into_iter().enumerate().rev() {
        out.push(WyckoffRow {
            letter: letters[i].to_string(),
            multiplicity: r.multiplicity,
            site_symmetry: r.site_symmetry,
            coordinates: r.coordinates,
            miller_indices: r.face,
        });
    }
    Ok(out)
}

pub(crate) fn primitive_slice_vec(v: IntVec3) -> IntVec3 {
    let g = gcd_u128(
        gcd_u128(
            u128::from(v[0].unsigned_abs()),
            u128::from(v[1].unsigned_abs()),
        ),
        u128::from(v[2].unsigned_abs()),
    );
    if g == 0 {
        return v;
    }
    let g_i128 = i128::try_from(g).expect("gcd fits in i128");
    [
        i64::try_from(i128::from(v[0]) / g_i128).expect("fits i64"),
        i64::try_from(i128::from(v[1]) / g_i128).expect("fits i64"),
        i64::try_from(i128::from(v[2]) / g_i128).expect("fits i64"),
    ]
}

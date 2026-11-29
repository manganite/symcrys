//! Computed basic and limiting crystal forms for the 32 crystal classes.

use std::collections::HashSet;

use crate::cell_transformation::LatticeAxes;
use crate::error::Result;
use crate::integers::{echelon_vec3, nullspace_vec3};
use crate::lattice::{CrystalFamily, crystal_family};
use crate::linalg::{
    IntMat3, IntVec3, Mat3, Vec3, apply, cross, det, dot, inverse, multiply, norm, normalize,
    transpose,
};
use crate::operations::RawCartesianOperation;
use crate::point_groups::class_data::{
    class_data, class_setting_data, hexagonal_in_rhombohedral, setting_basis,
    setting_lattice_operations,
};
use crate::point_groups::class_symbols::class_setting_symbols;
use crate::point_groups::core::settings_raw;
use crate::point_groups::form_types::{
    CRYSTAL_FORM_TYPE_KEYS, CRYSTAL_FORM_TYPES, CrystalFormTypeKey, form_distinction,
};
use crate::point_groups::identify::key_of_complete_group;
use crate::point_groups::keys::{MagneticPointGroupKey, PointGroupKey};
use crate::point_groups::properties::holohedry_of_family;
use crate::point_groups::wyckoff_rows::{
    apply_to_face, computed_wyckoff_rows, echelon_basis, face_rank, format_face, pattern_span,
    point_rank, primitive_slice_vec, subspace_orbit,
};
use crate::tolerances::ROUNDING_EPSILON;

const RHOMBOHEDRAL_3: IntMat3 = [[2, -1, -1], [1, 1, -2], [1, 1, 1]];

#[derive(Debug, Clone)]
pub(crate) struct FormRow {
    pub letter: String,
    pub basic: bool,
    pub form_type: CrystalFormTypeKey,
    pub miller_indices: String,
    pub condition: Option<String>,
}

fn limiting_order_exceptions(short_symbol: &str) -> &'static [CrystalFormTypeKey] {
    match short_symbol {
        "321" | "32" => &[
            CrystalFormTypeKey::TrigonalDipyramid,
            CrystalFormTypeKey::Rhombohedron,
        ],
        _ => &[],
    }
}

fn first_limiting_face_exceptions(short_symbol: &str) -> &'static [&'static str] {
    match short_symbol {
        "32" | "-3m" => &["h,k,2k-h"],
        "3m" => &["h,k,2k-h", "0,1,-1"],
        _ => &[],
    }
}

fn pattern_span_of_face(miller: &str) -> Vec<IntVec3> {
    let parts: Vec<&str> = miller.split(',').collect();
    let three = if parts.len() == 4 {
        format!("{},{},{}", parts[0], parts[1], parts[3])
    } else {
        miller.to_string()
    };
    pattern_span(&three, ['h', 'k', 'l'])
}

fn holohedry_of(key: PointGroupKey, setting: usize) -> Result<(PointGroupKey, usize)> {
    let holo = holohedry_of_family(crystal_family(class_data(key).crystal_system));
    let axis = class_setting_data(key, setting)?.unique_axis;
    let Some(ua) = axis else {
        return Ok((holo, 1));
    };
    let idx = settings_raw(MagneticPointGroupKey::White(holo))?
        .into_iter()
        .find(|s| s.unique_axis == Some(ua))
        .expect("holohedry setting matches unique axis")
        .index;
    Ok((holo, idx))
}

fn near_vec(a: Vec3, b: Vec3) -> bool {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs() < ROUNDING_EPSILON
}

fn same_matrix(a: Mat3, b: Mat3) -> bool {
    (0..3).all(|i| (0..3).all(|j| (a[i][j] - b[i][j]).abs() < ROUNDING_EPSILON))
}

fn eigensymmetry(normals: &[Vec3]) -> Result<Vec<Mat3>> {
    let mut points = normals.to_vec();
    let n0 = normals[0];
    let other = normals
        .iter()
        .copied()
        .find(|&n| norm(cross(n0, n)) > ROUNDING_EPSILON)
        .expect("eigensymmetry only called for >= 3 non-collinear normals");
    let z = normalize(cross(n0, other));
    let spans = normals.iter().any(|&n| dot(n, z).abs() > ROUNDING_EPSILON);
    if !spans {
        points.push(z);
        points.push([-z[0], -z[1], -z[2]]);
    }

    let a = points[0];
    let b = points
        .iter()
        .copied()
        .find(|&p| norm(cross(a, p)) > ROUNDING_EPSILON)
        .expect("non-collinear pair");
    let ab_cross = cross(a, b);
    let third = points
        .iter()
        .copied()
        .find(|&p| dot(ab_cross, p).abs() > ROUNDING_EPSILON)
        .expect("spanning triple");
    let inv = inverse(transpose([a, b, third]))?;

    let mut out = Vec::new();
    let dot_ab = dot(a, b);
    let dot_a3 = dot(a, third);
    let dot_b3 = dot(b, third);
    for &p in &points {
        for &q in &points {
            if (dot(p, q) - dot_ab).abs() > ROUNDING_EPSILON {
                continue;
            }
            for &r in &points {
                if (dot(p, r) - dot_a3).abs() > ROUNDING_EPSILON
                    || (dot(q, r) - dot_b3).abs() > ROUNDING_EPSILON
                {
                    continue;
                }
                let t = multiply(transpose([p, q, r]), inv);
                let keeps = normals
                    .iter()
                    .all(|&x| normals.iter().any(|&y| near_vec(apply(t, x), y)));
                let z_kept = spans
                    || points[points.len() - 2..]
                        .iter()
                        .any(|&y| near_vec(apply(t, z), y));
                if keeps && z_kept && !out.iter().any(|&m| same_matrix(m, t)) {
                    out.push(t);
                }
            }
        }
    }
    Ok(out)
}

fn form_type_of_normals(normals: &[Vec3]) -> Result<(CrystalFormTypeKey, Option<&'static str>)> {
    let n = normals.len();
    if n == 1 {
        return Ok((CrystalFormTypeKey::Pedion, None));
    }
    if n == 2 {
        let neg = [-normals[1][0], -normals[1][1], -normals[1][2]];
        return Ok((
            if near_vec(normals[0], neg) {
                CrystalFormTypeKey::Pinacoid
            } else {
                CrystalFormTypeKey::Sphenoid
            },
            None,
        ));
    }

    let group = eigensymmetry(normals)?;
    let cart_ops: Vec<RawCartesianOperation> = group
        .iter()
        .map(|&m| RawCartesianOperation::spatial(m))
        .collect();
    let identified = key_of_complete_group(&cart_ops)
        .expect("form eigensymmetry must be a crystallographic point group");
    let class_syms: Vec<String> = settings_raw(identified)?
        .into_iter()
        .map(|s| s.symbol)
        .collect();

    let by_group: Vec<CrystalFormTypeKey> = CRYSTAL_FORM_TYPE_KEYS
        .iter()
        .copied()
        .filter(|&k| {
            let ft = CRYSTAL_FORM_TYPES[k.ordinal()];
            ft.faces == n && class_syms.iter().any(|sym| sym == ft.eigensymmetry)
        })
        .collect();

    if by_group.len() == 1 {
        return Ok((by_group[0], None));
    }

    let f = normals[0];
    let mut axis = 0_usize;
    for &m in &group {
        if det(m) > 0.0 || !near_vec(apply(m, f), f) {
            continue;
        }
        let tr = m[0][0] + m[1][1] + m[2][2];
        if (tr - 1.0).abs() > ROUNDING_EPSILON {
            continue;
        }
        let cols: [Vec3; 3] = [
            [1.0 - m[0][0], -m[1][0], -m[2][0]],
            [-m[0][1], 1.0 - m[1][1], -m[2][1]],
            [-m[0][2], -m[1][2], 1.0 - m[2][2]],
        ];
        let d = cols
            .into_iter()
            .find(|&v| norm(v) > ROUNDING_EPSILON)
            .expect("reflection has non-zero mirror normal");
        let u = normalize(d);
        let order = group
            .iter()
            .filter(|&&r| det(r) > 0.0 && near_vec(apply(r, u), u))
            .count();
        axis = axis.max(order);
    }

    let by_axis: Vec<CrystalFormTypeKey> = by_group
        .into_iter()
        .filter(|&k| {
            form_distinction(k)
                .mirror_axis
                .is_none_or(|req| req == axis)
        })
        .collect();
    if by_axis.len() == 1 {
        return Ok((by_axis[0], None));
    }

    let mut abs = [f[0].abs(), f[1].abs(), f[2].abs()];
    abs.sort_by(f64::total_cmp);
    let condition = if (abs[0] - abs[1]).abs() < ROUNDING_EPSILON {
        "|h|<|l|"
    } else {
        "|h|>|l|"
    };
    let found = by_axis
        .into_iter()
        .find(|&k| form_distinction(k).condition == Some(condition))
        .expect("unique cubic (hhl) form kind");
    Ok((found, Some(condition)))
}

fn cubic_rank(vectors: &[IntVec3]) -> Vec<i64> {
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
        out.push(-(p as i64));
    }
    for row in rows {
        for x in row {
            out.push(-x);
        }
    }
    out
}

fn int_mat_mul(a: IntMat3, b: IntMat3) -> IntMat3 {
    let mut out = [[0_i64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn nullspace_n(rows: &[IntVec3], n: usize) -> Vec<IntVec3> {
    if n == 3 {
        return nullspace_vec3(rows);
    }
    let mut padded = rows.to_vec();
    for i in n..3 {
        let mut e = [0_i64; 3];
        e[i] = 1;
        padded.push(e);
    }
    nullspace_vec3(&padded)
}

fn intersect_spaces(a: &[IntVec3], b: &[IntVec3]) -> Vec<IntVec3> {
    let mut eqs = nullspace_vec3(a);
    eqs.extend(nullspace_vec3(b));
    nullspace_vec3(&eqs)
}

fn face_stabiliser(group: &[IntMat3], h: IntVec3) -> usize {
    group.iter().filter(|&&w| apply_to_face(w, h) == h).count()
}

fn face_orbit(ops: &[IntMat3], h: IntVec3) -> Vec<IntVec3> {
    let mut out = Vec::new();
    for &w in ops {
        let im = apply_to_face(w, h);
        if !out.contains(&im) {
            out.push(im);
        }
    }
    out
}

fn generic_faces(space: &[IntVec3], holo_ops: &[IntMat3]) -> Vec<IntVec3> {
    let coeffs: &[&[i64]] = match space.len() {
        1 => &[&[1]],
        2 => &[&[1, 3], &[3, 1], &[2, 5], &[5, 2]],
        _ => &[&[5, 3, 1], &[1, 3, 5], &[3, 5, 1]],
    };
    let faces: Vec<IntVec3> = coeffs
        .iter()
        .map(|c| {
            let mut sum = [0_i64; 3];
            for (r, row) in space.iter().enumerate() {
                for j in 0..3 {
                    sum[j] += c[r] * row[j];
                }
            }
            primitive_slice_vec(sum)
        })
        .collect();
    let least = faces
        .iter()
        .map(|&h| face_stabiliser(holo_ops, h))
        .min()
        .unwrap_or(0);
    faces
        .into_iter()
        .filter(|&h| face_stabiliser(holo_ops, h) == least)
        .collect()
}

struct FormCtx {
    ops: Vec<IntMat3>,
    holo_ops: Vec<IntMat3>,
    holo_rows: Vec<crate::point_groups::wyckoff_rows::WyckoffRow>,
    reciprocal: Mat3,
    family: CrystalFamily,
    rhombohedral: bool,
    face_exceptions: Vec<Vec<IntVec3>>,
    limiting_order: &'static [CrystalFormTypeKey],
}

impl FormCtx {
    const fn hex_family(&self) -> bool {
        matches!(self.family, CrystalFamily::Hexagonal)
    }

    const fn cubic(&self) -> bool {
        matches!(self.family, CrystalFamily::Cubic)
    }

    const fn bravais_miller(&self) -> bool {
        self.hex_family() && !self.rhombohedral
    }

    fn to_work(&self, h: IntVec3) -> IntVec3 {
        if self.rhombohedral {
            apply_to_face(hexagonal_in_rhombohedral(), h)
        } else {
            h
        }
    }

    fn to_own(&self, h: IntVec3) -> IntVec3 {
        if self.rhombohedral {
            primitive_slice_vec(apply_to_face(RHOMBOHEDRAL_3, h))
        } else {
            h
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn unit_normal(&self, h: IntVec3) -> Vec3 {
        normalize(apply(
            self.reciprocal,
            [h[0] as f64, h[1] as f64, h[2] as f64],
        ))
    }

    fn kinds(&self, space: &[IntVec3]) -> Result<Vec<(CrystalFormTypeKey, Option<&'static str>)>> {
        let gen_faces = generic_faces(space, &self.holo_ops);
        let sample_count = if self.cubic() && space.len() == 2 {
            gen_faces.len()
        } else {
            1
        };
        let mut out: Vec<(CrystalFormTypeKey, Option<&'static str>)> = Vec::new();
        for &h in &gen_faces[..sample_count] {
            let normals: Vec<Vec3> = face_orbit(&self.ops, h)
                .into_iter()
                .map(|x| self.unit_normal(x))
                .collect();
            let k = form_type_of_normals(&normals)?;
            if !out.iter().any(|&(t, _)| t == k.0) {
                out.push(k);
            }
        }
        out.sort_by_key(|&(_, cond)| match cond {
            Some("|h|<|l|") => 0,
            Some(_) => 1,
            None => 2,
        });
        Ok(out)
    }

    fn first_of(&self, space: &[IntVec3], basic_space: &[IntVec3]) -> Vec<IntVec3> {
        let spaces: Vec<Vec<IntVec3>> = subspace_orbit(&self.ops, space, apply_to_face)
            .into_iter()
            .map(|s| {
                let mapped: Vec<IntVec3> = s.into_iter().map(|h| self.to_own(h)).collect();
                echelon_basis(&mapped)
            })
            .collect();

        if let Some(listed) = spaces.iter().find(|s| self.face_exceptions.contains(s)) {
            return listed.iter().map(|&h| self.to_work(h)).collect();
        }

        let basic_own: Vec<IntVec3> = basic_space.iter().map(|&h| self.to_own(h)).collect();
        let basic_key = echelon_basis(&basic_own);

        let mut ranked: Vec<_> = spaces
            .into_iter()
            .map(|s| {
                let (rows, pivots) = echelon_vec3(&s);
                let integral = i64::from(!pivots.iter().enumerate().all(|(r, &p)| rows[r][p] == 1));
                let mut combined = basic_own.clone();
                combined.extend_from_slice(&s);
                let in_basic = i64::from(echelon_basis(&combined) != basic_key);
                let fam_rank = if self.hex_family() {
                    face_rank(&s)
                } else if self.cubic() {
                    cubic_rank(&s)
                } else {
                    point_rank(&s)
                };
                let mut key = vec![integral, in_basic];
                key.extend(fam_rank);
                (key, s)
            })
            .collect();
        ranked.sort_by(|(ka, _), (kb, _)| ka.cmp(kb));
        ranked
            .into_iter()
            .next()
            .expect("non-empty space orbit")
            .1
            .into_iter()
            .map(|h| self.to_work(h))
            .collect()
    }

    fn holohedry_letter(&self, space: &[IntVec3]) -> char {
        let orb: HashSet<Vec<IntVec3>> = subspace_orbit(&self.holo_ops, space, apply_to_face)
            .into_iter()
            .collect();
        let row = self
            .holo_rows
            .iter()
            .find(|r| orb.contains(&echelon_basis(&pattern_span_of_face(&r.miller_indices))))
            .expect("holohedry position exists");
        row.letter.chars().next().expect("non-empty letter")
    }

    fn face_string(&self, space: &[IntVec3]) -> String {
        let own: Vec<IntVec3> = space.iter().map(|&h| self.to_own(h)).collect();
        format_face(&echelon_basis(&own), self.bravais_miller())
    }

    fn subspaces_on_holohedry(&self, f: &[IntVec3]) -> Vec<Vec<IntVec3>> {
        let mut found: Vec<Vec<IntVec3>> = Vec::new();
        let mut found_set: HashSet<Vec<IntVec3>> = HashSet::new();
        let add_subspace = |found: &mut Vec<Vec<IntVec3>>,
                            found_set: &mut HashSet<Vec<IntVec3>>,
                            s: Vec<IntVec3>| {
            if s.is_empty() || s.len() >= f.len() {
                return;
            }
            let key = echelon_basis(&s);
            if found_set.insert(key.clone()) {
                found.push(key);
            }
        };

        for &w in &self.holo_ops {
            let mut eqs = Vec::with_capacity(3);
            for j in 0..3 {
                let mut row_eq = [0_i64; 3];
                for (r, &basis_vec) in f.iter().enumerate() {
                    row_eq[r] = apply_to_face(w, basis_vec)[j] - basis_vec[j];
                }
                eqs.push(row_eq);
            }
            let coeffs = nullspace_n(&eqs, f.len());
            if !coeffs.is_empty() {
                let basis_vecs: Vec<IntVec3> = coeffs
                    .iter()
                    .map(|c| {
                        let mut vec_h = [0_i64; 3];
                        for (r, &basis_vec) in f.iter().enumerate() {
                            for j in 0..3 {
                                vec_h[j] += c[r] * basis_vec[j];
                            }
                        }
                        vec_h
                    })
                    .collect();
                add_subspace(&mut found, &mut found_set, basis_vecs);
            }
        }

        loop {
            let before = found.len();
            let snapshot = found.clone();
            for a in &snapshot {
                for b in &snapshot {
                    add_subspace(&mut found, &mut found_set, intersect_spaces(a, b));
                }
            }
            if found.len() == before {
                break;
            }
        }
        found
    }

    fn limiting_forms_for(
        &self,
        f: &[IntVec3],
        basic: &[(CrystalFormTypeKey, Option<&'static str>)],
    ) -> Result<Vec<LimitingForm>> {
        let found = self.subspaces_on_holohedry(f);
        let site = face_stabiliser(&self.ops, generic_faces(f, &self.holo_ops)[0]);
        let mut limiting: Vec<LimitingForm> = Vec::new();
        let mut seen: HashSet<Vec<IntVec3>> = HashSet::new();
        for s in found {
            if seen.contains(&s) {
                continue;
            }
            for o in subspace_orbit(&self.ops, &s, apply_to_face) {
                seen.insert(o);
            }
            if face_stabiliser(&self.ops, generic_faces(&s, &self.holo_ops)[0]) != site {
                continue;
            }
            for (kind, condition) in self.kinds(&s)? {
                if basic.iter().any(|&(b, _)| b == kind) {
                    continue;
                }
                limiting.push(LimitingForm {
                    space: self.first_of(&s, f),
                    kind,
                    condition,
                });
            }
        }

        let contained = |a: &[IntVec3], b: &[IntVec3]| -> bool {
            a.len() < b.len()
                && subspace_orbit(&self.ops, b, apply_to_face)
                    .into_iter()
                    .any(|o| {
                        let mut combined = o.clone();
                        combined.extend_from_slice(a);
                        echelon_basis(&combined) == o
                    })
        };

        let mut filtered = Vec::with_capacity(limiting.len());
        for (i, l) in limiting.iter().enumerate() {
            let drop_it = limiting
                .iter()
                .enumerate()
                .any(|(j, m)| i != j && m.kind == l.kind && contained(&l.space, &m.space));
            if !drop_it {
                filtered.push(l.clone());
            }
        }

        let rank_key = |space: &[IntVec3]| {
            let parallel = i32::from(self.cubic() || !space.iter().all(|h| h[2] == 0));
            let letter_desc = -(i64::from(u32::from(self.holohedry_letter(space))));
            #[allow(clippy::cast_possible_wrap)]
            let dim_desc = -(space.len() as i64);
            (dim_desc, parallel, letter_desc)
        };
        filtered.sort_by(|a, b| {
            let ia = self.limiting_order.iter().position(|&k| k == a.kind);
            let ib = self.limiting_order.iter().position(|&k| k == b.kind);
            if let (Some(i), Some(j)) = (ia, ib) {
                i.cmp(&j)
            } else {
                rank_key(&a.space).cmp(&rank_key(&b.space))
            }
        });

        Ok(filtered)
    }
}

#[derive(Debug, Clone)]
struct LimitingForm {
    space: Vec<IntVec3>,
    kind: CrystalFormTypeKey,
    condition: Option<&'static str>,
}

pub(crate) fn computed_form_rows(key: PointGroupKey, setting: usize) -> Result<Vec<FormRow>> {
    let data = class_setting_data(key, setting)?;
    let short = class_setting_symbols(key, setting)?.short;
    let family = crystal_family(class_data(key).crystal_system);
    let rhombohedral = data.axes == Some(LatticeAxes::Rhombohedral);

    let own = setting_lattice_operations(key, setting)?;
    let ops: Vec<IntMat3> = if rhombohedral {
        own.into_iter()
            .map(|w| {
                let prod = int_mat_mul(int_mat_mul(RHOMBOHEDRAL_3, w), hexagonal_in_rhombohedral());
                prod.map(|r| r.map(|x| x / 3))
            })
            .collect()
    } else {
        own
    };

    let (holo_key, holo_setting) = holohedry_of(key, setting)?;
    let holo_ops = setting_lattice_operations(holo_key, holo_setting)?;
    let holo_rows = computed_wyckoff_rows(holo_key, holo_setting)?;

    let lengths = match family {
        CrystalFamily::Cubic => [1.0, 1.0, 1.0],
        CrystalFamily::Tetragonal | CrystalFamily::Hexagonal => [1.0, 1.0, 1.5556],
        _ => [1.0, 1.2071, 1.5556],
    };
    let mut basis = setting_basis(holo_key, holo_setting)?;
    for row in &mut basis {
        for (j, x) in row.iter_mut().enumerate() {
            *x *= lengths[j];
        }
    }
    let reciprocal = transpose(inverse(basis)?);

    let face_exceptions: Vec<Vec<IntVec3>> = first_limiting_face_exceptions(&short)
        .iter()
        .map(|p| echelon_basis(&pattern_span_of_face(p)))
        .collect();

    let ctx = FormCtx {
        ops,
        holo_ops,
        holo_rows,
        reciprocal,
        family,
        rhombohedral,
        face_exceptions,
        limiting_order: limiting_order_exceptions(&short),
    };

    let mut out = Vec::new();
    for wyckoff in computed_wyckoff_rows(key, setting)? {
        let mapped: Vec<IntVec3> = pattern_span_of_face(&wyckoff.miller_indices)
            .into_iter()
            .map(|h| ctx.to_work(h))
            .collect();
        let f = echelon_basis(&mapped);
        let basic = ctx.kinds(&f)?;
        for &(form_type, cond) in &basic {
            out.push(FormRow {
                letter: wyckoff.letter.clone(),
                basic: true,
                form_type,
                miller_indices: wyckoff.miller_indices.clone(),
                condition: cond.map(str::to_string),
            });
        }
        for lim in ctx.limiting_forms_for(&f, &basic)? {
            out.push(FormRow {
                letter: wyckoff.letter.clone(),
                basic: false,
                form_type: lim.kind,
                miller_indices: ctx.face_string(&lim.space),
                condition: lim.condition.map(str::to_string),
            });
        }
    }

    Ok(out)
}

//! Site symmetry and Cartesian orbits of directions under point-group operations.

use std::collections::{BTreeSet, HashMap};

use crate::closure::{check_group, ideal_of_list};
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{
    IDENTITY, Mat3, Vec3, apply, check_finite_vec3, multiply, norm, normalize, operator_norm,
};
use crate::operations::{RawCartesianOperation, check_cartesian_operations};
use crate::tolerances::{
    EPSILON, EXACT_PRODUCT_EPSILON, MAX_GROUP_ORDER, ROUNDING_EPSILON, ToleranceKind,
    ToleranceOptions,
};

/// Site symmetry of a direction under a finite point group.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SiteSymmetry {
    /// Ascending indices into the group's operations leaving the direction fixed.
    pub operations: Vec<usize>,
    /// Unit vector of the direction snapped onto the fixed space of its stabilizer.
    pub direction: Vec3,
    /// Number of equivalent directions (`order / stabilizer.len()`).
    pub multiplicity: usize,
    /// `true` if no non-identity operation fixes the direction (general position).
    pub general: bool,
}

fn check_unit_direction(v: Vec3) -> Result<Vec3> {
    check_finite_vec3(v, "Direction")?;
    if v == [0.0, 0.0, 0.0] {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("Direction must be a non-zero finite vector, not {v:?}"),
        ));
    }
    Ok(normalize(v))
}

fn is_identity(m: Mat3) -> bool {
    (0..3).all(|i| (0..3).all(|j| (m[i][j] - IDENTITY[i][j]).abs() < EPSILON))
}

fn near(a: Mat3, b: Mat3) -> bool {
    (0..3).all(|i| (0..3).all(|j| (a[i][j] - b[i][j]).abs() < ROUNDING_EPSILON))
}

fn mat_diff(a: Mat3, b: Mat3) -> Mat3 {
    [
        [a[0][0] - b[0][0], a[0][1] - b[0][1], a[0][2] - b[0][2]],
        [a[1][0] - b[1][0], a[1][1] - b[1][1], a[1][2] - b[1][2]],
        [a[2][0] - b[2][0], a[2][1] - b[2][1], a[2][2] - b[2][2]],
    ]
}

fn fixed_space_projector(w: Mat3, order: usize) -> Result<Mat3> {
    let mut powers = vec![IDENTITY];
    let mut p = w;
    while !near(p, IDENTITY) {
        powers.push(p);
        if powers.len() > order {
            return Err(SymcrysError::new(
                ErrorKind::InvalidGeometry,
                format!("Operation is not an element of a finite group of {order} elements"),
            ));
        }
        p = multiply(p, w);
    }
    #[allow(clippy::cast_precision_loss)]
    let inv_len = 1.0 / (powers.len() as f64);
    let mut sum = [[0.0; 3]; 3];
    for m in powers {
        for i in 0..3 {
            for j in 0..3 {
                sum[i][j] += m[i][j] * inv_len;
            }
        }
    }
    Ok(sum)
}

struct Element {
    projector: Mat3,
    indices: Vec<usize>,
}

fn elements_of(operations: &[RawCartesianOperation]) -> Result<Vec<Element>> {
    let mut projectors = vec![IDENTITY];
    let order = operations.len();
    for &op in operations {
        let proj = fixed_space_projector(op.cartesian, order)?;
        if proj
            .iter()
            .all(|row| row.iter().all(|x| x.abs() < ROUNDING_EPSILON))
        {
            continue;
        }
        if !projectors.iter().any(|&q| near(proj, q)) {
            projectors.push(proj);
        }
    }
    Ok(projectors
        .into_iter()
        .map(|proj| {
            let indices = operations
                .iter()
                .enumerate()
                .filter_map(|(i, op)| near(multiply(op.cartesian, proj), proj).then_some(i))
                .collect();
            Element {
                projector: proj,
                indices,
            }
        })
        .collect())
}

fn checked_exact_list(
    operations: &[RawCartesianOperation],
    tolerance: f64,
    who: &str,
) -> Result<Vec<RawCartesianOperation>> {
    let within = tolerance.min(ToleranceKind::Operations.upper_bound());
    check_cartesian_operations(operations, within)?;
    if operations.len() > MAX_GROUP_ORDER {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "{who}: the list has {} operations, more than {MAX_GROUP_ORDER}",
                operations.len()
            ),
        ));
    }
    check_group(operations, within.max(EPSILON), who)?;
    let exact = ideal_of_list(operations, within.max(EPSILON))?;
    let deviation = operations
        .iter()
        .zip(&exact)
        .fold(0.0_f64, |acc, (given, aligned)| {
            acc.max(operator_norm(mat_diff(given.cartesian, aligned.cartesian)))
        });
    if tolerance < deviation {
        return Err(SymcrysError::new(
            ErrorKind::InvalidTolerance,
            format!(
                "{who}: tolerance {tolerance} is below the deviation {deviation:.2e} of the operations from the exact group they approximate"
            ),
        ));
    }
    Ok(exact)
}

fn site_in_exact_group(
    operations: &[RawCartesianOperation],
    v: Vec3,
    tolerance: f64,
) -> Result<SiteSymmetry> {
    let elements = elements_of(operations)?;
    let mut best: Option<(Vec<usize>, f64, Vec3)> = None;
    for el in elements {
        let projected = apply(el.projector, v);
        let diff = [
            v[0] - projected[0],
            v[1] - projected[1],
            v[2] - projected[2],
        ];
        let distance = norm(diff);
        if distance >= tolerance || distance.is_nan() {
            continue;
        }
        let better = match &best {
            None => true,
            Some((best_idx, best_dist, _)) => {
                el.indices.len() > best_idx.len()
                    || (el.indices.len() == best_idx.len() && distance < *best_dist)
            }
        };
        if better {
            best = Some((el.indices, distance, projected));
        }
    }
    let (indices, _, projected) = best.expect("identity projector is always within tolerance");
    let multiplicity = if indices.is_empty() {
        operations.len()
    } else {
        operations.len() / indices.len()
    };
    let general = indices
        .iter()
        .all(|&i| is_identity(operations[i].cartesian));
    Ok(SiteSymmetry {
        operations: indices,
        direction: normalize(projected),
        multiplicity,
        general,
    })
}

pub(crate) fn site_symmetry_of_exact_group(
    operations: &[RawCartesianOperation],
    direction: Vec3,
    tolerance: f64,
) -> Result<SiteSymmetry> {
    let v = check_unit_direction(direction)?;
    site_in_exact_group(operations, v, tolerance)
}

pub(crate) fn site_symmetry_of_raw(
    operations: &[RawCartesianOperation],
    direction: Vec3,
    options: ToleranceOptions,
) -> Result<SiteSymmetry> {
    let tolerance = options.resolve(ToleranceKind::Directions)?;
    let v = check_unit_direction(direction)?;
    if operations.is_empty() {
        return Ok(SiteSymmetry {
            operations: Vec::new(),
            direction: v,
            multiplicity: 1,
            general: true,
        });
    }
    let exact = checked_exact_list(operations, tolerance, "site_symmetry_of")?;
    site_in_exact_group(&exact, v, tolerance)
}

pub(crate) fn orbit_of_raw(
    operations: &[RawCartesianOperation],
    direction: Vec3,
    options: ToleranceOptions,
) -> Result<Vec<(Vec3, Vec<usize>)>> {
    let tolerance = options.resolve(ToleranceKind::Directions)?;
    let v = check_unit_direction(direction)?;
    if operations.is_empty() {
        return Ok(vec![(v, Vec::new())]);
    }
    let exact = checked_exact_list(operations, tolerance, "orbit_of")?;
    let site = site_in_exact_group(&exact, v, tolerance)?;

    let mut product_cache: HashMap<(usize, usize), usize> = HashMap::new();
    let mut done = vec![false; exact.len()];
    let mut poles = Vec::new();

    for (i, op) in exact.iter().enumerate() {
        if done[i] {
            continue;
        }
        let mut coset_set = BTreeSet::new();
        for &h in &site.operations {
            let k = if let Some(&cached) = product_cache.get(&(i, h)) {
                cached
            } else {
                let prod_m = multiply(op.cartesian, exact[h].cartesian);
                let prod_tr = op.time_reversal != exact[h].time_reversal;
                let found = exact
                    .iter()
                    .position(|cand| {
                        cand.time_reversal == prod_tr
                            && (0..3).all(|r| {
                                (0..3).all(|c| {
                                    (cand.cartesian[r][c] - prod_m[r][c]).abs()
                                        < EXACT_PRODUCT_EPSILON
                                })
                            })
                    })
                    .ok_or_else(|| {
                        SymcrysError::new(
                            ErrorKind::InvalidInput,
                            "orbit_of: a product of the exact group is not in it",
                        )
                    })?;
                product_cache.insert((i, h), found);
                found
            };
            coset_set.insert(k);
        }
        let coset: Vec<usize> = coset_set.into_iter().collect();
        for &k in &coset {
            done[k] = true;
        }
        poles.push((normalize(apply(op.cartesian, site.direction)), coset));
    }

    Ok(poles)
}

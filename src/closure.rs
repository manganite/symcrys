//! Finite group closure, validation, and numerical idealization.

use std::collections::{HashMap, HashSet};

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{IDENTITY, Mat3, det, inverse, multiply, snap_with, trace, transpose};
use crate::operations::{RawCartesianOperation, check_cartesian_operations};
use crate::tolerances::{
    IDEAL_PASSES, IDEAL_RESIDUAL, IDEAL_SETTLED, IDEAL_SNAP, IDEAL_UNSETTLED, MAX_GROUP_ORDER,
    PRODUCT_MATCH,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct OpKindKey {
    rounded_trace: i64,
    proper: bool,
    time_reversal: bool,
}

#[allow(clippy::cast_possible_truncation)]
fn op_kind_key(op: RawCartesianOperation) -> OpKindKey {
    OpKindKey {
        rounded_trace: trace(op.cartesian).round() as i64,
        proper: det(op.cartesian) > 0.0,
        time_reversal: op.time_reversal,
    }
}

/// True if two operations agree in time reversal and every Cartesian entry within `tolerance`.
#[must_use]
pub(crate) fn same_within(
    a: RawCartesianOperation,
    b: RawCartesianOperation,
    tolerance: f64,
) -> bool {
    a.time_reversal == b.time_reversal
        && (0..3).all(|i| (0..3).all(|j| (a.cartesian[i][j] - b.cartesian[i][j]).abs() < tolerance))
}

fn mat_distance(a: Mat3, b: Mat3) -> f64 {
    let mut d = 0.0_f64;
    for i in 0..3 {
        for j in 0..3 {
            d = d.max((a[i][j] - b[i][j]).abs());
        }
    }
    d
}

fn mat_add(a: Mat3, b: Mat3) -> Mat3 {
    [
        [a[0][0] + b[0][0], a[0][1] + b[0][1], a[0][2] + b[0][2]],
        [a[1][0] + b[1][0], a[1][1] + b[1][1], a[1][2] + b[1][2]],
        [a[2][0] + b[2][0], a[2][1] + b[2][1], a[2][2] + b[2][2]],
    ]
}

fn mat_scale(a: Mat3, s: f64) -> Mat3 {
    [
        [a[0][0] * s, a[0][1] * s, a[0][2] * s],
        [a[1][0] * s, a[1][1] * s, a[1][2] * s],
        [a[2][0] * s, a[2][1] * s, a[2][2] * s],
    ]
}

/// Closes a set of indices under a group's product table `product(i, j)` in ascending order.
#[allow(dead_code)]
pub(crate) fn close_indices<F>(product: F, indices: &[usize]) -> Vec<usize>
where
    F: Fn(usize, usize) -> Option<usize>,
{
    let mut set = Vec::new();
    let mut member = HashSet::new();
    for &idx in indices {
        if member.insert(idx) {
            set.push(idx);
        }
    }
    let mut i = 0;
    while i < set.len() {
        for j in 0..=i {
            for k in [product(set[i], set[j]), product(set[j], set[i])]
                .into_iter()
                .flatten()
            {
                if member.insert(k) {
                    set.push(k);
                }
            }
        }
        i += 1;
    }
    set.sort_unstable();
    set
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub(crate) enum GroupDefect {
    Identity,
    Duplicate(usize, usize),
    Product(usize, usize),
}

#[allow(dead_code)]
pub(crate) fn group_defect(
    operations: &[RawCartesianOperation],
    tolerance: f64,
) -> Option<GroupDefect> {
    let n = operations.len();
    let mut by_kind: HashMap<OpKindKey, Vec<usize>> = HashMap::new();
    for (i, &op) in operations.iter().enumerate() {
        by_kind.entry(op_kind_key(op)).or_default().push(i);
    }

    let find = |target: RawCartesianOperation| -> Option<usize> {
        if let Some(indices) = by_kind.get(&op_kind_key(target))
            && let Some(&k) = indices
                .iter()
                .find(|&&i| same_within(operations[i], target, tolerance))
        {
            return Some(k);
        }
        (0..n).find(|&i| same_within(operations[i], target, tolerance))
    };

    for j in 1..n {
        for i in 0..j {
            if same_within(operations[i], operations[j], tolerance) {
                return Some(GroupDefect::Duplicate(i, j));
            }
        }
    }

    find(RawCartesianOperation::spatial(IDENTITY))?;
    if find(RawCartesianOperation::spatial(IDENTITY)).is_none() {
        return Some(GroupDefect::Identity);
    }

    for i in 0..n {
        for j in 0..n {
            let prod = RawCartesianOperation {
                cartesian: multiply(operations[i].cartesian, operations[j].cartesian),
                time_reversal: operations[i].time_reversal != operations[j].time_reversal,
            };
            if find(prod).is_none() {
                return Some(GroupDefect::Product(i, j));
            }
        }
    }
    None
}

/// Validates that `operations` already form a finite group within `tolerance`.
fn check_group(operations: &[RawCartesianOperation], tolerance: f64, name: &str) -> Result<()> {
    // Check identity separately first so `group_defect` doesn't return `None` via `?`.
    let n = operations.len();
    let has_id = (0..n).any(|i| {
        same_within(
            operations[i],
            RawCartesianOperation::spatial(IDENTITY),
            tolerance,
        )
    });
    if !has_id {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "{name}: the operations are not a group: the identity is not in the list (within tolerance {tolerance})"
            ),
        ));
    }
    if let Some(defect) = group_defect(operations, tolerance) {
        let why = match defect {
            GroupDefect::Identity => "the identity is not in the list".to_string(),
            GroupDefect::Duplicate(i, j) => format!("operations {i} and {j} are the same"),
            GroupDefect::Product(i, j) if i == j => {
                format!("the square of operation {i} is not in the list")
            }
            GroupDefect::Product(i, j) => {
                format!("the product of operations {i} and {j} is not in the list")
            }
        };
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{name}: the operations are not a group: {why} (within tolerance {tolerance})"),
        ));
    }
    Ok(())
}

/// Generates the group closure within `tolerance`, bounded by `MAX_GROUP_ORDER`.
pub(crate) fn close_within(
    operations: &[RawCartesianOperation],
    tolerance: f64,
    max_order: usize,
) -> Option<Vec<RawCartesianOperation>> {
    let mut group: Vec<RawCartesianOperation> = Vec::new();
    let mut by_kind: HashMap<OpKindKey, Vec<RawCartesianOperation>> = HashMap::new();

    let has = |by_kind: &HashMap<OpKindKey, Vec<RawCartesianOperation>>,
               op: RawCartesianOperation|
     -> bool {
        by_kind
            .get(&op_kind_key(op))
            .is_some_and(|list| list.iter().any(|&g| same_within(g, op, tolerance)))
    };

    let push = |group: &mut Vec<RawCartesianOperation>,
                by_kind: &mut HashMap<OpKindKey, Vec<RawCartesianOperation>>,
                op: RawCartesianOperation| {
        group.push(op);
        by_kind.entry(op_kind_key(op)).or_default().push(op);
    };

    push(
        &mut group,
        &mut by_kind,
        RawCartesianOperation::spatial(IDENTITY),
    );
    let mut generators: Vec<RawCartesianOperation> = Vec::new();
    for &op in operations {
        if has(&by_kind, op) {
            continue;
        }
        generators.push(op);
        let mut i = 0;
        while i < group.len() {
            for &gen_op in &generators {
                let product = RawCartesianOperation {
                    cartesian: multiply(group[i].cartesian, gen_op.cartesian),
                    time_reversal: group[i].time_reversal != gen_op.time_reversal,
                };
                if has(&by_kind, product) {
                    continue;
                }
                if group.len() >= max_order {
                    return None;
                }
                push(&mut group, &mut by_kind, product);
            }
            i += 1;
        }
    }
    Some(group)
}

fn near_copies(group: &[RawCartesianOperation], tolerance: f64) -> bool {
    let near = (10.0 * tolerance).min(0.1);
    for (i, &a) in group.iter().enumerate() {
        for &b in &group[i + 1..] {
            if same_within(a, b, near) {
                return true;
            }
        }
    }
    false
}

fn close_generators(
    operations: &[RawCartesianOperation],
    tolerance: f64,
) -> Result<Vec<RawCartesianOperation>> {
    check_cartesian_operations(operations, tolerance)?;
    let group = close_within(operations, tolerance, MAX_GROUP_ORDER).ok_or_else(|| {
        SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "The operations generate no finite point group within tolerance {tolerance} (more than {MAX_GROUP_ORDER} elements)"
            ),
        )
    })?;
    if near_copies(&group, tolerance) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "The operations generate {} elements within tolerance {tolerance}, some of them near copies of one operation",
                group.len()
            ),
        ));
    }
    Ok(group)
}

fn square_roots(m: Mat3) -> Result<(Mat3, Mat3)> {
    let mut y = m;
    let mut z = IDENTITY;
    for _ in 0..IDEAL_PASSES {
        let next_y = mat_scale(mat_add(y, inverse(z)?), 0.5);
        let next_z = mat_scale(mat_add(z, inverse(y)?), 0.5);
        let change = mat_distance(next_y, y);
        y = next_y;
        z = next_z;
        if change < IDEAL_SETTLED {
            break;
        }
    }
    Ok((y, z))
}

/// A finite point group with idealized Cartesian operations in product-table order.
#[derive(Debug)]
pub(crate) struct ValidatedGroup {
    operations: Vec<RawCartesianOperation>,
    deviation: f64,
    products: Vec<Vec<usize>>,
}

impl ValidatedGroup {
    /// Closes a set of generators and validates its idealization.
    pub(crate) fn from_generators(
        operations: &[RawCartesianOperation],
        tolerance: f64,
    ) -> Result<Self> {
        let closed = close_generators(operations, tolerance)?;
        Self::from_closure(operations, &closed, tolerance)
    }

    /// Skips idealization when the generated group exceeds the caller's order limit.
    pub(crate) fn from_generators_up_to(
        operations: &[RawCartesianOperation],
        tolerance: f64,
        max_order: usize,
    ) -> Result<Option<Self>> {
        let closed = close_generators(operations, tolerance)?;
        if closed.len() > max_order {
            return Ok(None);
        }
        Self::from_closure(operations, &closed, tolerance).map(Some)
    }

    /// Validates a complete operation list without adding elements or changing their indices.
    pub(crate) fn from_complete(
        operations: &[RawCartesianOperation],
        tolerance: f64,
        who: &str,
    ) -> Result<Self> {
        check_cartesian_operations(operations, tolerance)?;
        if operations.len() > MAX_GROUP_ORDER {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!(
                    "{who}: the list has {} operations, more than {MAX_GROUP_ORDER}",
                    operations.len()
                ),
            ));
        }
        check_group(operations, tolerance, who)?;
        idealize_group(operations, tolerance)
    }

    /// Projects a closed finite group `closed` onto the nearest exact orthogonal group and verifies
    /// that every input operation lies within `tolerance` of an exact element.
    fn from_closure(
        operations: &[RawCartesianOperation],
        closed: &[RawCartesianOperation],
        tolerance: f64,
    ) -> Result<Self> {
        let ideal = idealize_group(closed, tolerance)?;
        for &op in operations {
            let d = ideal
                .operations
                .iter()
                .filter(|e| e.time_reversal == op.time_reversal)
                .fold(f64::INFINITY, |acc, e| {
                    acc.min(mat_distance(e.cartesian, op.cartesian))
                });
            if d >= tolerance || d.is_nan() {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "The operations do not settle into a group within tolerance {tolerance}: an operation lies {d:.2} from the nearest exact element"
                    ),
                ));
            }
        }
        Ok(ideal)
    }

    pub(crate) fn operations(&self) -> &[RawCartesianOperation] {
        &self.operations
    }

    pub(crate) fn deviation(&self) -> f64 {
        self.deviation
    }

    pub(crate) fn product(&self, left: usize, right: usize) -> usize {
        self.products[left][right]
    }
}

fn build_product_table(group: &[RawCartesianOperation], tolerance: f64) -> Result<Vec<Vec<usize>>> {
    let n = group.len();
    let mut by_kind: HashMap<OpKindKey, Vec<usize>> = HashMap::new();
    for (k, &g) in group.iter().enumerate() {
        by_kind.entry(op_kind_key(g)).or_default().push(k);
    }

    let nearest = |target: RawCartesianOperation, candidates: &[usize]| -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for &k in candidates {
            if group[k].time_reversal != target.time_reversal {
                continue;
            }
            let d = mat_distance(group[k].cartesian, target.cartesian);
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((k, d));
            }
        }
        best.and_then(|(idx, d)| (d < PRODUCT_MATCH).then_some(idx))
    };

    let all_indices: Vec<usize> = (0..n).collect();
    let mut table = vec![vec![0; n]; n];
    for i in 0..n {
        for j in 0..n {
            let prod = RawCartesianOperation {
                cartesian: multiply(group[i].cartesian, group[j].cartesian),
                time_reversal: group[i].time_reversal != group[j].time_reversal,
            };
            let kind = op_kind_key(prod);
            let found = by_kind
                .get(&kind)
                .and_then(|c| nearest(prod, c))
                .or_else(|| nearest(prod, &all_indices))
                .ok_or_else(|| {
                    SymcrysError::new(
                        ErrorKind::InvalidInput,
                        format!("The operations do not form a group within tolerance {tolerance}"),
                    )
                })?;
            table[i][j] = found;
        }
    }
    Ok(table)
}

fn check_exact_group(
    group: &[RawCartesianOperation],
    table: &[Vec<usize>],
    tolerance: f64,
) -> Result<()> {
    let mut orthogonality = 0.0_f64;
    for op in group {
        let m = op.cartesian;
        for i in 0..3 {
            for j in 0..3 {
                let v = (m[0][i] * m[0][j] + m[1][i] * m[1][j] + m[2][i] * m[2][j])
                    - if i == j { 1.0 } else { 0.0 };
                orthogonality = orthogonality.max(v.abs());
            }
        }
    }

    let mut closure = 0.0_f64;
    for (x, op_x) in group.iter().enumerate() {
        for (y, op_y) in group.iter().enumerate() {
            let prod = multiply(op_x.cartesian, op_y.cartesian);
            closure = closure.max(mat_distance(prod, group[table[x][y]].cartesian));
        }
    }

    if !(orthogonality < IDEAL_RESIDUAL && closure < IDEAL_RESIDUAL) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "The operations do not settle into a group within tolerance {tolerance}: orthogonal to {orthogonality:.2}, closed to {closure:.2}"
            ),
        ));
    }

    for (x, &gx) in group.iter().enumerate() {
        for (y, &gy) in group.iter().enumerate().skip(x + 1) {
            if gx.time_reversal == gy.time_reversal
                && mat_distance(gx.cartesian, gy.cartesian) < tolerance
            {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "The operations do not settle into a group within tolerance {tolerance}: elements {x} and {y} collapsed onto one operation"
                    ),
                ));
            }
        }
    }
    Ok(())
}

fn idealize_group(group: &[RawCartesianOperation], tolerance: f64) -> Result<ValidatedGroup> {
    let n = group.len();
    let table = build_product_table(group, tolerance)?;
    let mut g: Vec<Mat3> = group.iter().map(|op| op.cartesian).collect();

    for pass in 0..=IDEAL_PASSES {
        let mut inverses = Vec::with_capacity(n);
        for &m in &g {
            inverses.push(inverse(m)?);
        }
        let mut next = vec![[[0.0; 3]; 3]; n];
        let mut change = 0.0_f64;
        #[allow(clippy::cast_precision_loss)]
        let inv_n = 1.0 / (n as f64);
        for x in 0..n {
            let mut sum = [[0.0; 3]; 3];
            for y in 0..n {
                let prod = multiply(g[table[x][y]], inverses[y]);
                sum = mat_add(sum, prod);
            }
            next[x] = mat_scale(sum, inv_n);
            change = change.max(mat_distance(next[x], g[x]));
        }
        g = next;
        if change < IDEAL_SETTLED {
            break;
        }
        if pass >= IDEAL_PASSES && change >= IDEAL_UNSETTLED {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("The operations do not settle into a group within tolerance {tolerance}"),
            ));
        }
    }

    #[allow(clippy::cast_precision_loss)]
    let inv_n = 1.0 / (n as f64);
    let mut metric = [[0.0; 3]; 3];
    for &m in &g {
        metric = mat_add(metric, mat_scale(multiply(transpose(m), m), inv_n));
    }
    let (root, inv_root) = square_roots(metric)?;

    let exact: Vec<RawCartesianOperation> = g
        .iter()
        .enumerate()
        .map(|(k, &m)| RawCartesianOperation {
            cartesian: snap_with(multiply(multiply(root, m), inv_root), IDEAL_SNAP),
            time_reversal: group[k].time_reversal,
        })
        .collect();

    check_exact_group(&exact, &table, tolerance)?;
    let deviation = exact.iter().zip(group.iter()).fold(0.0_f64, |acc, (a, b)| {
        acc.max(mat_distance(a.cartesian, b.cartesian))
    });

    Ok(ValidatedGroup {
        operations: exact,
        deviation,
        products: table,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ideal_group_snaps_slightly_perturbed_fourfold() {
        let s = 1e-6_f64;
        let c = (1.0 - s * s).sqrt();
        // Slightly rotated 4-fold with small rounding noise.
        let rot4 = [[0.0, -1.0, s], [1.0, 0.0, 0.0], [0.0, 0.0, c]];
        let ideal =
            ValidatedGroup::from_generators(&[RawCartesianOperation::spatial(rot4)], 1e-4).unwrap();
        assert_eq!(ideal.operations().len(), 4);
    }

    #[test]
    fn complete_groups_preserve_indices_and_generator_lists_are_closed() {
        let primed = RawCartesianOperation::magnetic(IDENTITY, true);
        let identity = RawCartesianOperation::spatial(IDENTITY);
        let operations = [primed, identity];

        assert_eq!(
            ValidatedGroup::from_complete(&[primed], 1e-5, "test")
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidInput
        );
        assert_eq!(
            ValidatedGroup::from_generators(&[primed], 1e-5)
                .unwrap()
                .operations()
                .len(),
            2
        );

        let group = ValidatedGroup::from_complete(&operations, 1e-5, "test").unwrap();
        assert_eq!(group.operations(), &operations);
        assert_eq!(group.product(0, 0), 1);
        assert_eq!(group.product(0, 1), 0);
        assert_eq!(group.product(1, 0), 0);
        assert_eq!(group.product(1, 1), 1);
    }
}

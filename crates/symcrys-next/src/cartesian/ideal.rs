//! The group a caller's operations generate within a tolerance, made exact (symcrys
//! `docs/conventions.md`, "Tolerances"): operations read from a file carry rounding errors
//! (√3/2 written as 0.866025); compared within the tolerance they still generate the right group,
//! but their matrices are a group only within an error, so they are replaced by the exact group
//! nearest to them.

use super::operation::{CartesianOp, IDENTITY, Rows, det, distance, mul, trace, transpose};
use crate::error::{Error, Result, ToleranceDefect};
use crate::math::Matrix;
use crate::op::{TimeReversal, no_time_reversal, time_reversal_product};
use crate::tolerances::{
    CALLER_GROUP_ORDER, IDEAL_PASSES, IDEAL_RESIDUAL, IDEAL_SETTLED, IDEAL_SNAP, IDEAL_UNSETTLED,
    NEAR_COPIES_BOUND, NEAR_COPIES_FACTOR, PRODUCT_MATCH,
};

/// Rounded trace, sign of the determinant, time reversal.
type Kind = (i64, bool, bool);

/// Lists of elements by kind.
type ByKind = Vec<(Kind, Vec<usize>)>;

/// The kind of an operation: rounded trace, sign of the determinant, time reversal; equal
/// operations have the same.
#[allow(clippy::cast_possible_truncation)]
fn kind_of(m: &Rows, reversed: bool) -> Kind {
    (trace(m).round() as i64, det(m) > 0.0, reversed)
}

pub(crate) fn same_within<T: TimeReversal>(
    a: &CartesianOp<T>,
    b: &CartesianOp<T>,
    tolerance: f64,
) -> bool {
    a.time_reversal() == b.time_reversal()
        && distance(a.matrix().rows(), b.matrix().rows()) < tolerance
}

fn op<T: TimeReversal>(m: Rows, t: T) -> CartesianOp<T> {
    CartesianOp::new(Matrix::new(m), t).expect("a product of orthogonal matrices is finite")
}

/// The group the operations generate within the tolerance, the identity first, then the
/// operations of the list that are new, then products in the order they are found; a new
/// operation is compared only with the operations of its kind.
///
/// # Errors
///
/// [`Error::OrderExceeded`] beyond [`CALLER_GROUP_ORDER`] elements; [`Error::NoGroupWithin`]
/// with [`ToleranceDefect::NearCopies`] where two elements are one operation with different
/// rounding errors.
pub(crate) fn close<T: TimeReversal>(
    operations: &[CartesianOp<T>],
    tolerance: f64,
) -> Result<Vec<CartesianOp<T>>> {
    let mut group: Vec<CartesianOp<T>> = Vec::new();
    let mut by_kind: ByKind = Vec::new();
    let has = |group: &[CartesianOp<T>], by_kind: &[(Kind, Vec<usize>)], o: &CartesianOp<T>| {
        let k = kind_of(o.matrix().rows(), o.reverses_time());
        by_kind
            .iter()
            .find(|(kind, _)| *kind == k)
            .is_some_and(|(_, list)| list.iter().any(|&i| same_within(&group[i], o, tolerance)))
    };
    let push = |group: &mut Vec<CartesianOp<T>>, by_kind: &mut ByKind, o: CartesianOp<T>| {
        let k = kind_of(o.matrix().rows(), o.reverses_time());
        match by_kind.iter_mut().find(|(kind, _)| *kind == k) {
            Some((_, list)) => list.push(group.len()),
            None => by_kind.push((k, vec![group.len()])),
        }
        group.push(o);
    };
    push(&mut group, &mut by_kind, op(IDENTITY, no_time_reversal()));
    let mut generators: Vec<CartesianOp<T>> = Vec::new();
    for s in operations {
        if has(&group, &by_kind, s) {
            continue;
        }
        generators.push(*s);
        let mut i = 0;
        while i < group.len() {
            for t in &generators {
                let product = op(
                    mul(group[i].matrix().rows(), t.matrix().rows()),
                    time_reversal_product(group[i].time_reversal(), t.time_reversal()),
                );
                if has(&group, &by_kind, &product) {
                    continue;
                }
                if group.len() >= CALLER_GROUP_ORDER {
                    return Err(Error::OrderExceeded {
                        bound: CALLER_GROUP_ORDER,
                    });
                }
                push(&mut group, &mut by_kind, product);
            }
            i += 1;
        }
    }
    let near = (NEAR_COPIES_FACTOR * tolerance).min(NEAR_COPIES_BOUND);
    for (i, a) in group.iter().enumerate() {
        if let Some(j) = (i + 1..group.len()).find(|&j| same_within(a, &group[j], near)) {
            return Err(Error::NoGroupWithin(ToleranceDefect::NearCopies {
                first: i,
                second: j,
            }));
        }
    }
    Ok(group)
}

fn add(a: &Rows, b: &Rows) -> Rows {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][j] + b[i][j]))
}

fn scale(a: &Rows, s: f64) -> Rows {
    a.map(|r| r.map(|x| x * s))
}

/// The inverse by the adjugate.
fn inverse(m: &Rows) -> Rows {
    let d = det(m);
    let c = |i: usize, j: usize| {
        let (r0, r1) = ((i + 1) % 3, (i + 2) % 3);
        let (c0, c1) = ((j + 1) % 3, (j + 2) % 3);
        m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0]
    };
    std::array::from_fn(|i| std::array::from_fn(|j| c(j, i) / d))
}

/// The square root of a symmetric positive definite matrix near the identity and its inverse,
/// by the iteration of Denman and Beavers (Y ← (Y + Z⁻¹)/2, Z ← (Z + Y⁻¹)/2 from Y = M, Z = 1).
fn square_roots(m: &Rows) -> (Rows, Rows) {
    let (mut y, mut z) = (*m, IDENTITY);
    for _ in 0..IDEAL_PASSES {
        let next_y = scale(&add(&y, &inverse(&z)), 0.5);
        let next_z = scale(&add(&z, &inverse(&y)), 0.5);
        let change = distance(&next_y, &y);
        (y, z) = (next_y, next_z);
        if change < IDEAL_SETTLED {
            break;
        }
    }
    (y, z)
}

/// An entry within [`IDEAL_SNAP`] of 0, ±1/2, ±√2/2, ±√3/2 or ±1 set to it.
fn snap(m: &Rows) -> Rows {
    let exact = [0.0, 0.5, 2.0_f64.sqrt() / 2.0, 3.0_f64.sqrt() / 2.0, 1.0];
    m.map(|row| {
        row.map(|x| {
            exact
                .iter()
                .find(|&&e| (x.abs() - e).abs() < IDEAL_SNAP)
                .map_or(x, |&e| if e == 0.0 { 0.0 } else { e.copysign(x) })
        })
    })
}

/// A group made exact and how far it lies from the closure it was made from.
pub(crate) struct Ideal<T: TimeReversal> {
    pub(crate) operations: Vec<CartesianOp<T>>,
    pub(crate) deviation: f64,
}

/// The closure `closed` of the caller's `operations` made exact: each matrix f(x) replaced by the
/// mean of f(xy)·f(y)⁻¹ over the group until nothing changes, an exact representation nearby,
/// made orthogonal by its invariant metric M = (1/n) Σ fᵀf as M^½·f·M^−½; entries near exact
/// values set to them; then checked.
///
/// # Errors
///
/// [`Error::NoGroupWithin`]: [`ToleranceDefect::Unsettled`] where a product is near no element or
/// the averaging does not settle, [`ToleranceDefect::Residual`] where the result is not a group of
/// orthogonal matrices to [`IDEAL_RESIDUAL`], [`ToleranceDefect::NearCopies`] where two elements
/// settle onto one operation, [`ToleranceDefect::FarFrom`] where an operation of the caller lies
/// the tolerance or farther from every element of its time reversal.
#[allow(clippy::too_many_lines)] // the steps of one computation, in order
pub(crate) fn idealise<T: TimeReversal>(
    operations: &[CartesianOp<T>],
    group: &[CartesianOp<T>],
    tolerance: f64,
) -> Result<Ideal<T>> {
    let n = group.len();
    let unsettled = || Error::NoGroupWithin(ToleranceDefect::Unsettled);
    let rows: Vec<Rows> = group.iter().map(|g| *g.matrix().rows()).collect();
    // The product table: the element nearest to each product, of the same time reversal.
    let mut table = vec![vec![0_usize; n]; n];
    for x in 0..n {
        for y in 0..n {
            let p = mul(&rows[x], &rows[y]);
            let t = time_reversal_product(group[x].time_reversal(), group[y].time_reversal());
            let kind = kind_of(&p, crate::op::reverses(t));
            let nearest = |same_kind: bool| {
                (0..n)
                    .filter(|&k| group[k].time_reversal() == t)
                    .filter(|&k| !same_kind || kind_of(&rows[k], group[k].reverses_time()) == kind)
                    .map(|k| (distance(&rows[k], &p), k))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .filter(|(d, _)| *d < PRODUCT_MATCH)
                    .map(|(_, k)| k)
            };
            table[x][y] = nearest(true)
                .or_else(|| nearest(false))
                .ok_or_else(unsettled)?;
        }
    }
    // The averaging: f(x) ← (1/n) Σ_y f(xy)·f(y)⁻¹.
    let mut f = rows.clone();
    #[allow(clippy::cast_precision_loss)]
    let weight = 1.0 / n as f64;
    let mut pass = 0;
    loop {
        let inverses: Vec<Rows> = f.iter().map(inverse).collect();
        let mut change = 0.0_f64;
        let next: Vec<Rows> = (0..n)
            .map(|x| {
                let sum = (0..n).fold([[0.0; 3]; 3], |s, y| {
                    add(&s, &mul(&f[table[x][y]], &inverses[y]))
                });
                let mean = scale(&sum, weight);
                change = change.max(distance(&mean, &f[x]));
                mean
            })
            .collect();
        f = next;
        if change < IDEAL_SETTLED {
            break;
        }
        if pass >= IDEAL_PASSES {
            if change < IDEAL_UNSETTLED {
                break;
            }
            return Err(unsettled());
        }
        pass += 1;
    }
    let metric = f.iter().fold([[0.0; 3]; 3], |s, m| {
        add(&s, &scale(&mul(&transpose(m), m), weight))
    });
    let (root, inverse_root) = square_roots(&metric);
    let exact: Vec<Rows> = f
        .iter()
        .map(|m| snap(&mul(&mul(&root, m), &inverse_root)))
        .collect();
    // A small last step does not prove a group: the result is checked.
    let mut orthogonality = 0.0_f64;
    for m in &exact {
        orthogonality = orthogonality.max(distance(&mul(&transpose(m), m), &IDENTITY));
    }
    let mut closure = 0.0_f64;
    for x in 0..n {
        for y in 0..n {
            closure = closure.max(distance(&mul(&exact[x], &exact[y]), &exact[table[x][y]]));
        }
    }
    if orthogonality >= IDEAL_RESIDUAL
        || closure >= IDEAL_RESIDUAL
        || orthogonality.is_nan()
        || closure.is_nan()
    {
        return Err(Error::NoGroupWithin(ToleranceDefect::Residual {
            orthogonality,
            closure,
        }));
    }
    for x in 0..n {
        for y in x + 1..n {
            if group[x].time_reversal() == group[y].time_reversal()
                && distance(&exact[x], &exact[y]) < tolerance
            {
                return Err(Error::NoGroupWithin(ToleranceDefect::NearCopies {
                    first: x,
                    second: y,
                }));
            }
        }
    }
    let ideal: Vec<CartesianOp<T>> = exact
        .iter()
        .zip(group)
        .map(|(m, g)| op(*m, g.time_reversal()))
        .collect();
    // Every operation of the caller within the tolerance of an element of its time reversal.
    for (index, o) in operations.iter().enumerate() {
        let deviation = ideal
            .iter()
            .filter(|e| e.time_reversal() == o.time_reversal())
            .map(|e| distance(e.matrix().rows(), o.matrix().rows()))
            .fold(f64::INFINITY, f64::min);
        if deviation >= tolerance || deviation.is_nan() {
            return Err(Error::NoGroupWithin(ToleranceDefect::FarFrom {
                index,
                deviation,
            }));
        }
    }
    let deviation = exact
        .iter()
        .zip(&rows)
        .map(|(a, b)| distance(a, b))
        .fold(0.0, f64::max);
    Ok(Ideal {
        operations: ideal,
        deviation,
    })
}

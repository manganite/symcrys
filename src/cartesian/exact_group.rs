//! The group a caller's operations generate within a tolerance, made exact
//! (`docs/process/conventions.md`, "Tolerances"): operations read from a file carry rounding errors
//! (√3/2 written as 0.866025); compared within the tolerance they still generate the right group,
//! but their matrices are a group only within an error, so they are replaced by the exact group
//! nearest to them.

use super::operation::{CartesianOp, check_crystallographic_order, is_proper};
use crate::error::{Error, Result, ToleranceDefect};
use crate::math::Matrix;
use crate::op::{TimeReversal, no_time_reversal, time_reversal_product};
use crate::tolerances::{
    CALLER_GROUP_ORDER, EXACT_GROUP_PASSES, EXACT_GROUP_RESIDUAL, EXACT_GROUP_SNAP,
    HALF_LEAST_DISTANCE, NEAR_COPIES_FACTOR, exact_group_settled,
};

/// The operation of an error of the group made exact, which the public method that makes it names
/// after itself.
const OPERATION: &str = "group made exact of Cartesian operations";

/// Rounded trace, sign of the determinant, time reversal.
type Kind = (i64, bool, bool);

/// Lists of elements by kind.
type ByKind = Vec<(Kind, Vec<usize>)>;

/// The kind of an operation: rounded trace, sign of the determinant, time reversal; equal
/// operations have the same.
#[allow(clippy::cast_possible_truncation)]
fn kind_of<const N: usize>(m: &Matrix<f64, N>, reversed: bool) -> Kind {
    (m.rounded_trace().round() as i64, is_proper(m), reversed)
}

pub(crate) fn same_within<const N: usize, T: TimeReversal>(
    a: &CartesianOp<N, T>,
    b: &CartesianOp<N, T>,
    tolerance: f64,
) -> bool {
    a.time_reversal() == b.time_reversal()
        && a.matrix()
            .max_deviation_below(b.matrix(), tolerance)
            .is_some()
}

fn op<const N: usize, T: TimeReversal>(m: Matrix<f64, N>, t: T) -> CartesianOp<N, T> {
    CartesianOp::new(m, t).expect("a product of orthogonal matrices is finite")
}

/// The group the operations generate within the tolerance, the identity first, then the
/// operations of the list that are new, then products in the order they are found; a new
/// operation is compared only with the operations of its kind.
///
/// # Errors
///
/// [`Error::NotCrystallographicOrder`] for an element, as it is found, whose rotation part has an
/// order other than 1, 2, 3, 4, 5 or 6 within N times the distance of near copies in its trace;
/// [`Error::OrderExceeded`] beyond [`CALLER_GROUP_ORDER`] elements; [`Error::NoGroupWithin`] with
/// [`ToleranceDefect::NearCopies`] where two elements are one operation with different rounding
/// errors. Where N times the distance of near copies reaches the gaps between the traces of the
/// orders, from a tolerance of about 0.01, the closure of a rotation of another order may be
/// refused as near copies instead; the group made exact is checked again.
pub(crate) fn close<const N: usize, T: TimeReversal>(
    operations: &[CartesianOp<N, T>],
    tolerance: f64,
) -> Result<Vec<CartesianOp<N, T>>> {
    let mut group: Vec<CartesianOp<N, T>> = Vec::new();
    let mut by_kind: ByKind = Vec::new();
    let has =
        |group: &[CartesianOp<N, T>], by_kind: &[(Kind, Vec<usize>)], o: &CartesianOp<N, T>| {
            let k = kind_of(o.matrix(), o.has_time_reversal());
            by_kind
                .iter()
                .find(|(kind, _)| *kind == k)
                .is_some_and(|(_, list)| list.iter().any(|&i| same_within(&group[i], o, tolerance)))
        };
    let push = |group: &mut Vec<CartesianOp<N, T>>, by_kind: &mut ByKind, o: CartesianOp<N, T>| {
        let k = kind_of(o.matrix(), o.has_time_reversal());
        match by_kind.iter_mut().find(|(kind, _)| *kind == k) {
            Some((_, list)) => list.push(group.len()),
            None => by_kind.push((k, vec![group.len()])),
        }
        group.push(o);
    };
    push(
        &mut group,
        &mut by_kind,
        op(Matrix::identity(), no_time_reversal()),
    );
    let near = (NEAR_COPIES_FACTOR * tolerance).min(HALF_LEAST_DISTANCE);
    // Each element is refused as it is found where its rotation part has another order than those
    // the bound of near copies is derived for, so that the closure of such a rotation does not
    // run on to the largest order; its trace sums N entries, each within `near`.
    #[allow(clippy::cast_precision_loss)]
    let bound = N as f64 * near;
    let mut generators: Vec<CartesianOp<N, T>> = Vec::new();
    for s in operations {
        if has(&group, &by_kind, s) {
            continue;
        }
        generators.push(*s);
        let mut i = 0;
        while i < group.len() {
            for t in &generators {
                let product = op(
                    group[i].matrix().rounded_mul(t.matrix()),
                    time_reversal_product(group[i].time_reversal(), t.time_reversal()),
                );
                if has(&group, &by_kind, &product) {
                    continue;
                }
                check_crystallographic_order(product.matrix(), None, bound)?;
                if group.len() >= CALLER_GROUP_ORDER {
                    return Err(Error::OrderExceeded {
                        operation: OPERATION,
                        bound: CALLER_GROUP_ORDER,
                    });
                }
                push(&mut group, &mut by_kind, product);
            }
            i += 1;
        }
    }
    for (i, a) in group.iter().enumerate() {
        if let Some(j) = (i + 1..group.len()).find(|&j| same_within(a, &group[j], near)) {
            return Err(Error::NoGroupWithin {
                operation: OPERATION,
                tolerance_defect: ToleranceDefect::NearCopies {
                    first: i,
                    second: j,
                },
            });
        }
    }
    Ok(group)
}

/// The square root of a symmetric positive definite matrix near the identity and its inverse,
/// by the iteration of Denman and Beavers (Y ← (Y + Z⁻¹)/2, Z ← (Z + Y⁻¹)/2 from Y = M, Z = 1),
/// with the number of passes it took.
///
/// # Errors
///
/// [`Error::Singular`] where an iterate is singular, which a matrix near the identity is not;
/// [`Error::NoGroupWithin`] with [`ToleranceDefect::Unsettled`] where it does not settle.
fn square_roots<const N: usize>(
    m: &Matrix<f64, N>,
) -> Result<(Matrix<f64, N>, Matrix<f64, N>, usize)> {
    let settled = exact_group_settled(1, N);
    let (mut y, mut z) = (*m, Matrix::identity());
    for pass in 1..=EXACT_GROUP_PASSES {
        let next_y = y.rounded_add(&z.rounded_inverse()?).rounded_scale(0.5);
        let next_z = z.rounded_add(&y.rounded_inverse()?).rounded_scale(0.5);
        let change = next_y.max_deviation(&y);
        (y, z) = (next_y, next_z);
        if change < settled {
            return Ok((y, z, pass));
        }
    }
    Err(Error::NoGroupWithin {
        operation: OPERATION,
        tolerance_defect: ToleranceDefect::Unsettled,
    })
}

/// An entry within [`EXACT_GROUP_SNAP`] of 0, ±1/2, ±√2/2, ±√3/2 or ±1 set to it.
fn snap<const N: usize>(m: &Matrix<f64, N>) -> Matrix<f64, N> {
    let exact = [0.0, 0.5, 2.0_f64.sqrt() / 2.0, 3.0_f64.sqrt() / 2.0, 1.0];
    m.map(|x| {
        exact
            .iter()
            .find(|&&e| (x.abs() - e).abs() < EXACT_GROUP_SNAP)
            .map_or(x, |&e| if e == 0.0 { 0.0 } else { e.copysign(x) })
    })
}

/// A group made exact and how far it lies from the closure it was made from.
pub(crate) struct ExactGroup<const N: usize, T: TimeReversal> {
    pub(crate) operations: Vec<CartesianOp<N, T>>,
    pub(crate) deviation: f64,
    /// What the construction took, for the tests of its margins.
    #[cfg(test)]
    pub(crate) measures: Measures,
}

/// The figures of one construction of a group made exact, against the thresholds of the crate.
#[cfg(test)]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Measures {
    /// The passes of the averaging and of the square root of the metric.
    pub(crate) passes: usize,
    pub(crate) root_passes: usize,
    /// The largest change of an entry by [`snap`].
    pub(crate) snapped: f64,
    /// The residuals of the result: orthogonality and closure, per entry.
    pub(crate) orthogonality: f64,
    pub(crate) closure: f64,
    /// Whether the product table derived from its generators is the table of the element
    /// nearest to each product.
    pub(crate) nearest_table: bool,
}

/// The closure `group` of the caller's `operations` made exact: each matrix f(x) replaced by the
/// mean of f(xy)·f(y)⁻¹ over the group until nothing changes, an exact representation nearby,
/// made orthogonal by its invariant metric M = (1/n) Σ fᵀf as M^½·f·M^−½; entries near exact
/// values set to them; then checked.
///
/// # Errors
///
/// [`Error::NoGroupWithin`]: [`ToleranceDefect::Unsettled`] where a product of two elements is not
/// within [`HALF_LEAST_DISTANCE`] of an element of its time reversal, its entry of the product
/// table derived from the columns of the generators, where the averaging does not settle or where a
/// matrix on the way is singular; [`ToleranceDefect::Residual`] where the result is not a group of
/// orthogonal matrices to [`EXACT_GROUP_RESIDUAL`]; [`ToleranceDefect::NearCopies`] where two
/// elements settle onto one operation; [`ToleranceDefect::FarFrom`] where an operation of the
/// caller lies the tolerance or farther from every element of its time reversal.
#[allow(clippy::too_many_lines)] // the steps of one computation, in order
pub(crate) fn make_exact<const N: usize, T: TimeReversal>(
    operations: &[CartesianOp<N, T>],
    group: &[CartesianOp<N, T>],
    tolerance: f64,
) -> Result<ExactGroup<N, T>> {
    let n = group.len();
    let unsettled = || Error::NoGroupWithin {
        operation: OPERATION,
        tolerance_defect: ToleranceDefect::Unsettled,
    };
    let matrices: Vec<Matrix<f64, N>> = group.iter().map(|g| *g.matrix()).collect();
    // The elements by kind, each list in the order of the group, the kind of each computed once.
    let mut by_kind: ByKind = Vec::new();
    for (k, g) in group.iter().enumerate() {
        let kind = kind_of(&matrices[k], g.has_time_reversal());
        match by_kind.iter_mut().find(|(c, _)| *c == kind) {
            Some((_, list)) => list.push(k),
            None => by_kind.push((kind, vec![k])),
        }
    }
    // The element nearest to the product xy, of its time reversal, first among those of its kind.
    let nearest_to_product = |x: usize, y: usize| {
        let p = matrices[x].rounded_mul(&matrices[y]);
        let t = time_reversal_product(group[x].time_reversal(), group[y].time_reversal());
        let kind = kind_of(&p, crate::op::reverses(t));
        let nearest = |candidates: &mut dyn Iterator<Item = usize>| {
            candidates
                .filter(|&k| group[k].time_reversal() == t)
                .filter_map(|k| {
                    matrices[k]
                        .max_deviation_below(&p, HALF_LEAST_DISTANCE)
                        .map(|d| (d, k))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, k)| k)
        };
        let same_kind = by_kind
            .iter()
            .find(|(c, _)| *c == kind)
            .map_or(&[][..], |(_, list)| list.as_slice());
        nearest(&mut same_kind.iter().copied())
            .or_else(|| nearest(&mut (0..n)))
            .ok_or_else(unsettled)
    };
    // The product table, table[x][y] the element xy, by columns: the column of a generator g by
    // the nearest element to each product, and that of an element zg from those of z and g, as
    // x(zg) = (xz)g. An element not reached from the generators so far is the next generator.
    let mut table = vec![vec![0_usize; n]; n];
    let mut reached = vec![false; n];
    let mut found: Vec<usize> = Vec::new();
    let mut generators: Vec<usize> = Vec::new();
    for g in 0..n {
        if reached[g] {
            continue;
        }
        for (x, row) in table.iter_mut().enumerate() {
            row[g] = nearest_to_product(x, g)?;
        }
        reached[g] = true;
        found.push(g);
        generators.push(g);
        let mut i = 0;
        while i < found.len() {
            let z = found[i];
            for &h in &generators {
                let w = table[z][h];
                if reached[w] {
                    continue;
                }
                for x in 0..n {
                    let xzh = table[table[x][z]][h];
                    table[x][w] = xzh;
                }
                reached[w] = true;
                found.push(w);
            }
            i += 1;
        }
    }
    // Each product of the other columns lies within half the least distance of its entry, as the
    // search ensures for the columns of the generators; the entry, (xz)h for x(zh), has its time
    // reversal.
    for x in 0..n {
        for y in (0..n).filter(|y| !generators.contains(y)) {
            if matrices[x]
                .rounded_mul(&matrices[y])
                .max_deviation_below(&matrices[table[x][y]], HALF_LEAST_DISTANCE)
                .is_none()
            {
                return Err(unsettled());
            }
        }
    }
    #[cfg(test)]
    let nearest_table =
        (0..n).all(|x| (0..n).all(|y| nearest_to_product(x, y).ok() == Some(table[x][y])));
    // The averaging: f(x) ← (1/n) Σ_y f(xy)·f(y)⁻¹.
    let mut f = matrices.clone();
    #[allow(clippy::cast_precision_loss)]
    let weight = 1.0 / n as f64;
    let settled = exact_group_settled(n, N);
    let mut pass = 0;
    loop {
        let inverses: Vec<Matrix<f64, N>> = f
            .iter()
            .map(|m| m.rounded_inverse().map_err(|_| unsettled()))
            .collect::<Result<_>>()?;
        let mut change = 0.0_f64;
        let next: Vec<Matrix<f64, N>> = (0..n)
            .map(|x| {
                let sum = (0..n).fold(Matrix::zero(), |s: Matrix<f64, N>, y| {
                    s.rounded_add(&f[table[x][y]].rounded_mul(&inverses[y]))
                });
                let mean = sum.rounded_scale(weight);
                change = change.max(mean.max_deviation(&f[x]));
                mean
            })
            .collect();
        f = next;
        pass += 1;
        if change < settled {
            break;
        }
        if pass >= EXACT_GROUP_PASSES {
            return Err(unsettled());
        }
    }
    let metric = f.iter().fold(Matrix::zero(), |s: Matrix<f64, N>, m| {
        s.rounded_add(&m.transpose().rounded_mul(m).rounded_scale(weight))
    });
    let (root, inverse_root, root_passes) = square_roots(&metric).map_err(|_| unsettled())?;
    #[cfg(not(test))]
    let _ = root_passes;
    let orthogonal: Vec<Matrix<f64, N>> = f
        .iter()
        .map(|m| root.rounded_mul(m).rounded_mul(&inverse_root))
        .collect();
    let exact: Vec<Matrix<f64, N>> = orthogonal.iter().map(snap).collect();
    // A small last step does not prove a group: the result is checked.
    let mut orthogonality = 0.0_f64;
    for m in &exact {
        orthogonality = orthogonality.max(m.orthogonality_deviation());
    }
    let mut closure = 0.0_f64;
    for x in 0..n {
        for y in 0..n {
            closure = closure.max(
                exact[x]
                    .rounded_mul(&exact[y])
                    .max_deviation(&exact[table[x][y]]),
            );
        }
    }
    if orthogonality >= EXACT_GROUP_RESIDUAL
        || closure >= EXACT_GROUP_RESIDUAL
        || orthogonality.is_nan()
        || closure.is_nan()
    {
        return Err(Error::NoGroupWithin {
            operation: OPERATION,
            tolerance_defect: ToleranceDefect::Residual {
                orthogonality,
                closure,
            },
        });
    }
    for x in 0..n {
        for y in x + 1..n {
            if group[x].time_reversal() == group[y].time_reversal()
                && exact[x].max_deviation_below(&exact[y], tolerance).is_some()
            {
                return Err(Error::NoGroupWithin {
                    operation: OPERATION,
                    tolerance_defect: ToleranceDefect::NearCopies {
                        first: x,
                        second: y,
                    },
                });
            }
        }
    }
    let made: Vec<CartesianOp<N, T>> = exact
        .iter()
        .zip(group)
        .map(|(m, g)| op(*m, g.time_reversal()))
        .collect();
    // Every operation of the caller within the tolerance of an element of its time reversal.
    for (index, o) in operations.iter().enumerate() {
        let candidates = || {
            made.iter()
                .filter(|e| e.time_reversal() == o.time_reversal())
        };
        if candidates().any(|e| {
            e.matrix()
                .max_deviation_below(o.matrix(), tolerance)
                .is_some()
        }) {
            continue;
        }
        let deviation = candidates()
            .map(|e| e.matrix().max_deviation(o.matrix()))
            .fold(f64::INFINITY, f64::min);
        return Err(Error::NoGroupWithin {
            operation: OPERATION,
            tolerance_defect: ToleranceDefect::FarFrom { index, deviation },
        });
    }
    let deviation = exact
        .iter()
        .zip(&matrices)
        .map(|(a, b)| a.max_deviation(b))
        .fold(0.0, f64::max);
    Ok(ExactGroup {
        operations: made,
        deviation,
        #[cfg(test)]
        measures: Measures {
            passes: pass,
            root_passes,
            snapped: orthogonal
                .iter()
                .zip(&exact)
                .map(|(a, b)| a.max_deviation(b))
                .fold(0.0, f64::max),
            orthogonality,
            closure,
            nearest_table,
        },
    })
}

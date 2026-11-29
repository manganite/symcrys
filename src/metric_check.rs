//! Exact and rounding-aware lattice metric preservation check (`W^T G W = G` in the Cartesian
//! frame), shared across 2D (`symcrys::plane`) and 3D (`symcrys::cell`).

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::integers::{det2, det3_checked};

/// Returns `true` if `w` is `+I` or `-I` (which preserves every metric identically).
#[must_use]
fn is_plus_minus_identity(w: &[&[i64]]) -> bool {
    let n = w.len();
    [1_i64, -1_i64]
        .into_iter()
        .any(|sign| (0..n).all(|i| (0..n).all(|j| w[i][j] == if i == j { sign } else { 0 })))
}

/// Determinant of a 2×2 or 3×3 `BigInt` matrix.
fn exact_det_and_adjugate(m: &[Vec<BigInt>]) -> (BigInt, Vec<Vec<BigInt>>) {
    let n = m.len();
    if n == 2 {
        let det = m[0][0].mul(&m[1][1]).sub(&m[0][1].mul(&m[1][0]));
        let adj = vec![
            vec![m[1][1].clone(), m[0][1].neg()],
            vec![m[1][0].neg(), m[0][0].clone()],
        ];
        return (det, adj);
    }
    debug_assert_eq!(n, 3);
    let cofactor = |i: usize, j: usize| -> BigInt {
        let r0 = usize::from(i == 0);
        let r1 = if i == 2 { 1 } else { 2 };
        let c0 = usize::from(j == 0);
        let c1 = if j == 2 { 1 } else { 2 };
        let minor = m[r0][c0].mul(&m[r1][c1]).sub(&m[r0][c1].mul(&m[r1][c0]));
        if (i + j).is_multiple_of(2) {
            minor
        } else {
            minor.neg()
        }
    };
    let mut adj = vec![vec![BigInt::zero(); 3]; 3];
    for (i, row) in adj.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = cofactor(j, i);
        }
    }
    let det = m[0][0]
        .mul(&adj[0][0])
        .add(&m[0][1].mul(&adj[1][0]))
        .add(&m[0][2].mul(&adj[2][0]));
    (det, adj)
}

/// Checks `det(W) == ±1` in exact integers for a 2×2 or 3×3 matrix `w`.
pub(crate) fn check_lattice_operation(w: &[&[i64]], index: usize, who: &str) -> Result<()> {
    let error = |det: &dyn std::fmt::Display| {
        SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "{who}: the matrix of operation {index} has determinant {det}, not ±1: it is no operation of a lattice"
            ),
        )
    };
    let fast_det = if w.len() == 2 {
        Some(det2(std::array::from_fn(|i| {
            std::array::from_fn(|j| w[i][j])
        })))
    } else {
        det3_checked(std::array::from_fn(|i| std::array::from_fn(|j| w[i][j])))
    };
    if let Some(det) = fast_det {
        return if matches!(det, -1 | 1) {
            Ok(())
        } else {
            Err(error(&det))
        };
    }
    let m: Vec<Vec<BigInt>> = w
        .iter()
        .map(|row| row.iter().map(|&x| BigInt::from_i64(x)).collect())
        .collect();
    let (det, _) = exact_det_and_adjugate(&m);
    if !det.is_plus_minus_one() {
        return Err(error(&det));
    }
    Ok(())
}

/// Basis-dependent data computed once for every operation `W` in a list.
struct BasisParts {
    n: usize,
    lengths: Vec<f64>,
    b: Vec<Vec<f64>>,
    x: Vec<Vec<f64>>,
    abs_b: Vec<Vec<f64>>,
    abs_x: Vec<Vec<f64>>,
    residual: f64,
}

#[allow(clippy::cast_precision_loss)]
fn basis_parts(basis: &[&[f64]]) -> BasisParts {
    let n = basis.len();
    let eps = f64::EPSILON;

    let mut lengths = vec![0.0_f64; n];
    for j in 0..n {
        let mut max_col = 0.0_f64;
        for row in basis {
            max_col = max_col.max(row[j].abs());
        }
        if max_col == 0.0 {
            lengths[j] = 0.0;
        } else {
            let mut sum_sq = 0.0_f64;
            for row in basis {
                let s = row[j] / max_col;
                sum_sq += s * s;
            }
            lengths[j] = max_col * sum_sq.sqrt();
        }
    }

    let mut b = vec![vec![0.0_f64; n]; n];
    for i in 0..n {
        for j in 0..n {
            b[i][j] = basis[i][j] / lengths[j];
        }
    }

    let x = inverse_f64(&b);
    let abs_b = abs_f64(&b);
    let abs_x = abs_f64(&x);
    let mut res_err = mat_mul_f64(&b, &x);
    for (i, row) in res_err.iter_mut().enumerate() {
        row[i] -= 1.0;
    }
    let residual = largest_abs_f64(&res_err)
        + (n as f64) * eps * largest_abs_f64(&mat_mul_f64(&abs_b, &abs_x));
    BasisParts {
        n,
        lengths,
        b,
        x,
        abs_b,
        abs_x,
        residual,
    }
}

/// Computes `|R^T R - I|_max` and a strict forward rounding bound for `R = B W B^{-1}` with
/// unit-scaled columns of `B`.
#[allow(clippy::cast_precision_loss)]
fn metric_deviation(w: &[&[i64]], parts: &BasisParts) -> (f64, f64) {
    let n = parts.n;
    let eps = f64::EPSILON;

    let mut scaled = vec![vec![0.0_f64; n]; n];
    for i in 0..n {
        for j in 0..n {
            let wij = w[i][j] as f64;
            scaled[i][j] = if w[i][j] == 0 {
                0.0
            } else {
                wij * (parts.lengths[i] / parts.lengths[j])
            };
        }
    }

    let r = mat_mul_f64(&mat_mul_f64(&parts.b, &scaled), &parts.x);
    let r_t = transpose_f64(&r);
    let rtr = mat_mul_f64(&r_t, &r);

    let mut deviation = 0.0_f64;
    for (i, row) in rtr.iter().enumerate() {
        for (j, &v) in row.iter().enumerate() {
            let diff = (v - if i == j { 1.0 } else { 0.0 }).abs();
            if !diff.is_finite() {
                return (f64::INFINITY, f64::INFINITY);
            }
            deviation = deviation.max(diff);
        }
    }

    let big = 1.0_f64.max(largest_abs_f64(&r));
    let abs_scaled = abs_f64(&scaled);
    let products = 2.0
        * (n as f64)
        * eps
        * largest_abs_f64(&mat_mul_f64(
            &mat_mul_f64(&parts.abs_b, &abs_scaled),
            &parts.abs_x,
        ));
    let error_of_r = products + (n as f64) * big * parts.residual;
    let nf = n as f64;
    let bound = 2.0 * nf * big * error_of_r + nf * nf * eps * big * big;
    (deviation, bound)
}

fn inverse_f64(m: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = m.len();
    if n == 2 {
        let d = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        return vec![
            vec![m[1][1] / d, -m[0][1] / d],
            vec![-m[1][0] / d, m[0][0] / d],
        ];
    }
    let cofactor = |i: usize, j: usize| -> f64 {
        let r0 = usize::from(i == 0);
        let r1 = if i == 2 { 1 } else { 2 };
        let c0 = usize::from(j == 0);
        let c1 = if j == 2 { 1 } else { 2 };
        let minor = m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0];
        if (i + j).is_multiple_of(2) {
            minor
        } else {
            -minor
        }
    };
    let d = m[0][0] * cofactor(0, 0) + m[0][1] * cofactor(0, 1) + m[0][2] * cofactor(0, 2);
    let mut inv = vec![vec![0.0; 3]; 3];
    for (i, row) in inv.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = cofactor(j, i) / d;
        }
    }
    inv
}

fn mat_mul_f64(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = a.len();
    let mut out = vec![vec![0.0_f64; n]; n];
    for i in 0..n {
        for j in 0..n {
            let mut sum = 0.0_f64;
            for k in 0..n {
                sum += a[i][k] * b[k][j];
            }
            out[i][j] = sum;
        }
    }
    out
}

fn transpose_f64(a: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = a.len();
    let mut out = vec![vec![0.0_f64; n]; n];
    for (i, row) in a.iter().enumerate() {
        for (j, &v) in row.iter().enumerate() {
            out[j][i] = v;
        }
    }
    out
}

fn abs_f64(a: &[Vec<f64>]) -> Vec<Vec<f64>> {
    a.iter()
        .map(|row| row.iter().map(|&x| x.abs()).collect())
        .collect()
}

fn largest_abs_f64(a: &[Vec<f64>]) -> f64 {
    let mut best = 0.0_f64;
    for row in a {
        for &v in row {
            if !v.is_finite() {
                return f64::INFINITY;
            }
            best = best.max(v.abs());
        }
    }
    best
}

fn decide(deviation: f64, bound: f64, tolerance: f64) -> Option<bool> {
    if !deviation.is_finite() || !bound.is_finite() {
        return None;
    }
    if deviation + bound < tolerance {
        return Some(true);
    }
    if deviation - bound >= tolerance {
        return Some(false);
    }
    None
}

/// Decomposes a finite `f64` into `(mantissa, exponent)` with `value == mantissa * 2^exponent`.
fn binary_float(x: f64) -> (BigInt, i32) {
    if x == 0.0 {
        return (BigInt::zero(), 0);
    }
    let bits = x.to_bits();
    let negative = (bits >> 63) != 0;
    let exp_bits = i32::try_from((bits >> 52) & 0x7ff).expect("11-bit exponent fits in i32");
    let frac = bits & ((1_u64 << 52) - 1);
    let (mant, exp) = if exp_bits == 0 {
        (frac, -1074)
    } else {
        (frac | (1_u64 << 52), exp_bits - 1075)
    };
    let big = BigInt::from_u64(mant);
    (if negative { big.neg() } else { big }, exp)
}

fn exact_mat_mul(a: &[Vec<BigInt>], b: &[Vec<BigInt>]) -> Vec<Vec<BigInt>> {
    let n = a.len();
    let mut out = vec![vec![BigInt::zero(); n]; n];
    for i in 0..n {
        for j in 0..n {
            let mut sum = BigInt::zero();
            for k in 0..n {
                sum = sum.add(&a[i][k].mul(&b[k][j]));
            }
            out[i][j] = sum;
        }
    }
    out
}

fn exact_transpose(a: &[Vec<BigInt>]) -> Vec<Vec<BigInt>> {
    let n = a.len();
    let mut out = vec![vec![BigInt::zero(); n]; n];
    for (i, row) in a.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            out[j][i] = cell.clone();
        }
    }
    out
}

fn keeps_metric_exactly(w: &[&[i64]], basis: &[&[f64]], tolerance: f64) -> bool {
    let n = basis.len();
    let parts: Vec<Vec<(BigInt, i32)>> = basis
        .iter()
        .map(|row| row.iter().map(|&v| binary_float(v)).collect())
        .collect();
    let min_exp = parts.iter().flatten().map(|(_, e)| *e).min().unwrap_or(0);
    let b: Vec<Vec<BigInt>> = parts
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|(m, e)| m.shl(u32::try_from(e - min_exp).expect("non-negative shift")))
                .collect()
        })
        .collect();
    let g = exact_mat_mul(&exact_transpose(&b), &b);
    let wb: Vec<Vec<BigInt>> = w
        .iter()
        .map(|row| row.iter().map(|&v| BigInt::from_i64(v)).collect())
        .collect();
    let wgw = exact_mat_mul(&exact_mat_mul(&exact_transpose(&wb), &g), &wb);
    let mut delta = vec![vec![BigInt::zero(); n]; n];
    for i in 0..n {
        for j in 0..n {
            delta[i][j] = wgw[i][j].sub(&g[i][j]);
        }
    }
    let (det, adj) = exact_det_and_adjugate(&b);
    let m = exact_mat_mul(&exact_mat_mul(&exact_transpose(&adj), &delta), &adj);

    let (t_m, t_e) = binary_float(tolerance);
    let right = t_m.mul(&det).mul(&det);
    for row in m {
        for x in row {
            let lhs = x.abs();
            let ok = if t_e >= 0 {
                let shifted_rhs = right.shl(u32::try_from(t_e).expect("non-negative shift"));
                lhs < shifted_rhs
            } else {
                let shifted_lhs = lhs.shl(u32::try_from(-t_e).expect("non-negative shift"));
                shifted_lhs < right
            };
            if !ok {
                return false;
            }
        }
    }
    true
}

/// Decides whether integer lattice operation `w` preserves the metric of `basis` within
/// `tolerance` (measured as `|R^T R - I|_max < tolerance` for `R = B W B^{-1}`), using exact
/// dyadic integer arithmetic whenever floating-point rounding could change the result.
#[cfg(test)]
pub(crate) fn keeps_metric(w: &[&[i64]], basis: &[&[f64]], tolerance: f64) -> bool {
    let parts = basis_parts(basis);
    keeps_metric_with_parts(w, basis, &parts, tolerance)
}

fn keeps_metric_with_parts(
    w: &[&[i64]],
    basis: &[&[f64]],
    parts: &BasisParts,
    tolerance: f64,
) -> bool {
    if is_plus_minus_identity(w) {
        return true;
    }
    let (deviation, bound) = metric_deviation(w, parts);
    decide(deviation, bound, tolerance).unwrap_or_else(|| keeps_metric_exactly(w, basis, tolerance))
}

fn exact_product_i64<const N: usize>(a: [[i64; N]; N], b: [[i64; N]; N]) -> Option<[[i64; N]; N]> {
    let mut out = [[0_i64; N]; N];
    for i in 0..N {
        for j in 0..N {
            let mut sum = Some(0_i128);
            for k in 0..N {
                let prod = i128::from(a[i][k]) * i128::from(b[k][j]);
                sum = sum.and_then(|s| s.checked_add(prod));
            }
            if let Some(s) = sum {
                out[i][j] = i64::try_from(s).ok()?;
            } else {
                // Exact fallback when i128 addition overflows (e.g. entries near i64::MIN).
                let mut big = BigInt::zero();
                for k in 0..N {
                    big = big.add(&BigInt::from_i64(a[i][k]).mul(&BigInt::from_i64(b[k][j])));
                }
                let s: i128 = big.to_string().parse().ok()?;
                out[i][j] = i64::try_from(s).ok()?;
            }
        }
    }
    Some(out)
}

/// Returns ascending 0-based indices of operations in `ops` whose matrix `W` keeps the metric of
/// `basis` within `tolerance`. Validates `det W == ±1` for every operation. When `closed` is true,
/// refuses a kept set where two kept operations have a product that stands in `ops` and was
/// dropped.
pub(crate) fn kept_indices<const N: usize>(
    ops: &[([[i64; N]; N], bool)],
    basis: &[[f64; N]; N],
    tolerance: f64,
    who: &str,
    closed: bool,
) -> Result<Vec<usize>> {
    for (idx, (w, _)) in ops.iter().enumerate() {
        let w_ref: [&[i64]; N] = std::array::from_fn(|r| &w[r][..]);
        check_lattice_operation(&w_ref, idx, who)?;
    }

    let b_ref: [&[f64]; N] = std::array::from_fn(|r| &basis[r][..]);
    let parts = basis_parts(&b_ref);

    // Deduplicate equal (W, time_reversal) operations: equal entries are kept or dropped together.
    let mut by_key: HashMap<([[i64; N]; N], bool), usize> = HashMap::with_capacity(ops.len());
    let mut class_of: Vec<usize> = Vec::with_capacity(ops.len());
    let mut classes: Vec<usize> = Vec::new();
    for (idx, &op) in ops.iter().enumerate() {
        if let Some(&rep) = by_key.get(&op) {
            class_of.push(rep);
        } else {
            by_key.insert(op, idx);
            class_of.push(idx);
            classes.push(idx);
        }
    }

    let mut kept_class = vec![false; ops.len()];
    for &c in &classes {
        let w = &ops[c].0;
        let w_ref: [&[i64]; N] = std::array::from_fn(|r| &w[r][..]);
        kept_class[c] = keeps_metric_with_parts(&w_ref, &b_ref, &parts, tolerance);
    }

    if closed {
        let kept_classes: Vec<usize> = classes.iter().copied().filter(|&c| kept_class[c]).collect();
        for &a in &kept_classes {
            for &b in &kept_classes {
                if let Some(prod_w) = exact_product_i64(ops[a].0, ops[b].0) {
                    let prod_key = (prod_w, ops[a].1 ^ ops[b].1);
                    if let Some(&c) = by_key.get(&prod_key)
                        && !kept_class[c]
                    {
                        return Err(SymcrysError::new(
                            ErrorKind::InvalidInput,
                            format!(
                                "{who}: the kept operations are not closed under products: operation {a} and operation {b} keep the metric within the tolerance {tolerance}, their product, operation {c}, does not; the tolerance lies between two distortions of the cell {basis:?}: pass a smaller one to keep fewer operations or a larger one to keep more"
                            ),
                        ));
                    }
                }
            }
        }
    }

    Ok(class_of
        .iter()
        .enumerate()
        .filter_map(|(i, &c)| kept_class[c].then_some(i))
        .collect())
}

// --- Self-contained arbitrary-precision signed integer (zero runtime dependencies) ---------------

#[derive(Clone, PartialEq, Eq)]
struct BigInt {
    neg: bool,
    /// Little-endian base-2^32 limbs, normalized with no trailing zeros.
    limbs: Vec<u32>,
}

impl std::fmt::Display for BigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.limbs.is_empty() {
            return f.write_str("0");
        }
        if self.neg {
            f.write_str("-")?;
        }
        if let Some(&top) = self.limbs.last()
            && self.limbs.len() == 1
        {
            return write!(f, "{top}");
        }
        // Hex representation for multi-limb diagnostics.
        f.write_str("0x")?;
        for (i, &limb) in self.limbs.iter().rev().enumerate() {
            if i == 0 {
                write!(f, "{limb:x}")?;
            } else {
                write!(f, "{limb:08x}")?;
            }
        }
        Ok(())
    }
}

impl BigInt {
    const fn zero() -> Self {
        Self {
            neg: false,
            limbs: Vec::new(),
        }
    }

    fn from_u64(v: u64) -> Self {
        if v == 0 {
            return Self::zero();
        }
        let lo = u32::try_from(v & 0xffff_ffff).expect("masked low 32 bits");
        let hi = u32::try_from(v >> 32).expect("masked high 32 bits");
        let mut limbs = vec![lo];
        if hi != 0 {
            limbs.push(hi);
        }
        Self { neg: false, limbs }
    }

    fn from_i64(v: i64) -> Self {
        let mut out = Self::from_u64(v.unsigned_abs());
        out.neg = v < 0;
        out
    }

    fn normalize(&mut self) {
        while matches!(self.limbs.last(), Some(&0)) {
            self.limbs.pop();
        }
        if self.limbs.is_empty() {
            self.neg = false;
        }
    }

    fn neg(&self) -> Self {
        if self.limbs.is_empty() {
            return Self::zero();
        }
        Self {
            neg: !self.neg,
            limbs: self.limbs.clone(),
        }
    }

    fn abs(&self) -> Self {
        Self {
            neg: false,
            limbs: self.limbs.clone(),
        }
    }

    fn is_plus_minus_one(&self) -> bool {
        self.limbs.len() == 1 && self.limbs[0] == 1
    }

    fn cmp_abs(a: &[u32], b: &[u32]) -> Ordering {
        if a.len() != b.len() {
            return a.len().cmp(&b.len());
        }
        for i in (0..a.len()).rev() {
            if a[i] != b[i] {
                return a[i].cmp(&b[i]);
            }
        }
        Ordering::Equal
    }

    fn add_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
        let len = a.len().max(b.len());
        let mut out = Vec::with_capacity(len + 1);
        let mut carry = 0_u64;
        for i in 0..len {
            let av = u64::from(a.get(i).copied().unwrap_or(0));
            let bv = u64::from(b.get(i).copied().unwrap_or(0));
            let sum = av + bv + carry;
            out.push(u32::try_from(sum & 0xffff_ffff).expect("masked low 32 bits"));
            carry = sum >> 32;
        }
        if carry != 0 {
            out.push(u32::try_from(carry).expect("carry fits in u32"));
        }
        out
    }

    /// Computes `a - b` assuming `|a| >= |b|`.
    fn sub_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut out = Vec::with_capacity(a.len());
        let mut borrow = 0_i64;
        for (i, &av_u32) in a.iter().enumerate() {
            let av = i64::from(av_u32);
            let bv = i64::from(b.get(i).copied().unwrap_or(0));
            let mut diff = av - bv - borrow;
            if diff < 0 {
                diff += 1_i64 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(u32::try_from(diff).expect("limb difference fits in u32"));
        }
        out
    }

    fn add(&self, rhs: &Self) -> Self {
        if self.neg == rhs.neg {
            let mut out = Self {
                neg: self.neg,
                limbs: Self::add_abs(&self.limbs, &rhs.limbs),
            };
            out.normalize();
            return out;
        }
        match Self::cmp_abs(&self.limbs, &rhs.limbs) {
            Ordering::Greater => {
                let mut out = Self {
                    neg: self.neg,
                    limbs: Self::sub_abs(&self.limbs, &rhs.limbs),
                };
                out.normalize();
                out
            }
            Ordering::Less => {
                let mut out = Self {
                    neg: rhs.neg,
                    limbs: Self::sub_abs(&rhs.limbs, &self.limbs),
                };
                out.normalize();
                out
            }
            Ordering::Equal => Self::zero(),
        }
    }

    fn sub(&self, rhs: &Self) -> Self {
        self.add(&rhs.neg())
    }

    fn mul(&self, rhs: &Self) -> Self {
        if self.limbs.is_empty() || rhs.limbs.is_empty() {
            return Self::zero();
        }
        let mut out = vec![0_u32; self.limbs.len() + rhs.limbs.len()];
        for (i, &al) in self.limbs.iter().enumerate() {
            let mut carry = 0_u64;
            for (j, &bl) in rhs.limbs.iter().enumerate() {
                let prod = u64::from(al) * u64::from(bl) + u64::from(out[i + j]) + carry;
                out[i + j] = u32::try_from(prod & 0xffff_ffff).expect("masked low 32 bits");
                carry = prod >> 32;
            }
            out[i + rhs.limbs.len()] = u32::try_from(carry).expect("carry fits in u32");
        }
        let mut res = Self {
            neg: self.neg ^ rhs.neg,
            limbs: out,
        };
        res.normalize();
        res
    }

    fn shl(&self, bits: u32) -> Self {
        if self.limbs.is_empty() || bits == 0 {
            return self.clone();
        }
        let word_shift = (bits / 32) as usize;
        let bit_shift = bits % 32;
        let mut out = vec![0_u32; word_shift];
        if bit_shift == 0 {
            out.extend_from_slice(&self.limbs);
        } else {
            let mut carry = 0_u32;
            for &limb in &self.limbs {
                out.push((limb << bit_shift) | carry);
                carry = limb >> (32 - bit_shift);
            }
            if carry != 0 {
                out.push(carry);
            }
        }
        let mut res = Self {
            neg: self.neg,
            limbs: out,
        };
        res.normalize();
        res
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.neg, other.neg) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => Self::cmp_abs(&self.limbs, &other.limbs),
            (true, true) => Self::cmp_abs(&other.limbs, &self.limbs),
        }
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bigint_and_exact_metric_work_across_extreme_scales() {
        let w_row0 = [0_i64, -1];
        let w_row1 = [1_i64, 0];
        let w = [&w_row0[..], &w_row1[..]];

        let s = 1e200_f64;
        let b_row0 = [s, 0.0];
        let b_row1 = [0.0, s];
        let basis = [&b_row0[..], &b_row1[..]];
        assert!(keeps_metric(&w, &basis, 1e-12));

        let b_rect0 = [1.0, 0.0];
        let b_rect1 = [0.0, 1.0 + 1e-7];
        let basis_rect = [&b_rect0[..], &b_rect1[..]];
        assert!(!keeps_metric(&w, &basis_rect, 1e-8));
        assert!(keeps_metric(&w, &basis_rect, 1e-6));
    }
}

//! Fixed sets modulo a lattice of translations, in every dimension and for every rank of the
//! lattice: the points that an operation (W, w + t) fixes for a lattice translation t, with all
//! their lattice translates, exact (ITA 2016 § 1.2.2.4, pp. 15–17). The location of a symmetry
//! element is the fixed set of an operation reduced by its intrinsic translation (§ 1.2.3,
//! pp. 18–21), and a point with a site symmetry other than 1 lies on a fixed set.
//!
//! The operations (W, w + t), t in the lattice L, fall into classes with one location modulo L:
//! a translation s conjugates (W, w + t) into (W, w + t + (I − W)s), the element moved by s, and a
//! vector t of L in the kernel of I − W changes the intrinsic translation alone. So the locations
//! modulo L are one per coset of L modulo (I − W)L + (L ∩ ker(I − W)), a sublattice of full rank,
//! and the box of the diagonal of its Hermite normal form holds one t of each coset.
//!
//! The lattices are those of the catalogue: spanned by basis vectors eᵢ of the coordinate system,
//! ℤ in the periodic coordinates and {0} in the others, the centring translations of a group
//! further translations where it has them. A translation moves an element of a group of the
//! catalogue only along the periodic coordinates.

use crate::analysis::AffineOperationDescription;
use crate::analysis::descriptions::describe_parts;
use crate::analysis::orbits::caller::{fixing, image};
use crate::error::Result;
use crate::group::translations::TranslationLattice;
use crate::group::{Group, Law};
use crate::lattice::Coordinates;
use crate::math::exact::{self, BigFraction, Equation};
use crate::math::normal_form::{hermite, nullspace, relations};
use crate::math::wide::BigInt;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{NonMagnetic, SymOp, TimeReversal, TranslationPart};

const OPERATION: &str = "fixed set of an operation";

/// The lattices and further translations are small exact data of the catalogue.
const DATA: &str = "the lattices and translations of the catalogue are small exact data";

/// An integer as an exact fraction.
fn integer(x: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(x))
}

/// The order in which the coordinates of a flat are set to 0 and compared: from the last
/// backwards for the locations of symmetry elements and the sets of the Wyckoff positions, from
/// the first on for the origin of an identification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Order {
    /// From the last coordinate backwards.
    Backwards,
    /// From the first coordinate on.
    Forwards,
}

impl Order {
    /// The coordinates of N dimensions in the order.
    fn coordinates(self, n: usize) -> Vec<usize> {
        match self {
            Self::Backwards => (0..n).rev().collect(),
            Self::Forwards => (0..n).collect(),
        }
    }
}

/// The set of the points x with a·x = t, written as the location of a symmetry element: its
/// directions the shortest integer vectors of the reduced echelon basis of the solutions of
/// a·x = 0, the first non-zero component of each positive, each in the column of its first
/// non-zero component; its constant the solution whose coordinates are zero from the last
/// backwards, as far as the set allows.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow), named after `operation`, where a direction or the
/// constant does not fit.
///
/// # Panics
///
/// Where a·x = t has no solution, a fault of the caller in the crate.
pub(crate) fn location<const N: usize>(
    a: &exact::Rows<N>,
    t: &[BigFraction; N],
    operation: &'static str,
) -> Result<Coordinates<N>> {
    let (linear, point) = location_in(a, t, Order::Backwards, operation)?;
    Ok(Coordinates {
        linear,
        constant: Vector::new(exact::to_rationals(&point, operation)?),
    })
}

/// [`location`] in exact fractions, its constant the solution whose coordinates are zero in
/// `order`, as far as the set allows.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow), named after `operation`, where a direction does
/// not fit.
///
/// # Panics
///
/// Where a·x = t has no solution, a fault of the caller in the crate.
fn location_in<const N: usize>(
    a: &exact::Rows<N>,
    t: &[BigFraction; N],
    order: Order,
    operation: &'static str,
) -> Result<(Matrix<i64, N>, [BigFraction; N])> {
    solutions_in(
        a.iter().cloned().zip(t.iter().cloned()).collect(),
        order,
        operation,
    )
}

/// The set of the solutions of the equations `system`, written as [`location`] writes it, its
/// constant zero in `order` as far as the set allows. The reduced row echelon form of the system
/// gives both: the directions, a basis of the solutions of a·x = 0 in its reduced echelon form, so
/// that each has its own first non-zero component, the column of its parameter; and the constant,
/// the system with xᵢ = 0 added in the order while each equation is independent of those before,
/// until the solution is one point.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow), named after `operation`, where a direction does
/// not fit.
///
/// # Panics
///
/// Where the equations have no solution, a fault of the caller in the crate.
fn solutions_in<const N: usize>(
    system: Vec<Equation<N>>,
    order: Order,
    operation: &'static str,
) -> Result<(Matrix<i64, N>, [BigFraction; N])> {
    let (equations, pivots) =
        exact::reduced(system).expect("the equations of a flat have a solution");
    let coefficients: Vec<[BigFraction; N]> = equations.iter().map(|e| e.0.clone()).collect();
    let linear = in_columns(exact::primitive_echelon(
        &exact::kernel(&coefficients, &pivots),
        operation,
    )?);
    // A set through the origin has the origin as its constant: every coordinate is zero.
    if equations.iter().all(|e| e.1.is_zero()) {
        return Ok((linear, std::array::from_fn(|_| integer(0))));
    }
    let mut constrained = equations;
    for i in order.coordinates(N) {
        if constrained.len() == N {
            break;
        }
        let mut row: [BigFraction; N] = std::array::from_fn(|_| integer(0));
        row[i] = integer(1);
        let mut candidate = constrained.clone();
        candidate.push((row, integer(0)));
        // An equation xᵢ = 0 that depends on those before either adds nothing or contradicts
        // them; one that does not keeps the system solvable and fixes one more parameter.
        if let Some((next, _)) = exact::reduced(candidate)
            && next.len() > constrained.len()
        {
            constrained = next;
        }
    }
    let point: [BigFraction; N] = std::array::from_fn(|i| constrained[i].1.clone());
    Ok((linear, point))
}

/// The directions of a reduced echelon form, each in the column of its first non-zero
/// component, from the rows and the columns of their pivots.
fn in_columns<const N: usize>((directions, firsts): (Vec<[i64; N]>, Vec<usize>)) -> Matrix<i64, N> {
    let mut linear = [[0; N]; N];
    for (d, first) in directions.into_iter().zip(firsts) {
        for (row, x) in linear.iter_mut().zip(d) {
            row[first] = x;
        }
    }
    Matrix::new(linear)
}

/// The subspace along the integer `directions`, a flat through the origin, written as
/// [`location`] writes it: its directions the reduced echelon form of their span, its constant
/// the origin.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where a direction does not fit.
fn subspace<const N: usize>(
    directions: &[[i64; N]],
    operation: &'static str,
) -> Result<(Matrix<i64, N>, [BigFraction; N])> {
    Ok((
        in_columns(exact::integer_primitive_echelon(directions, operation)?),
        std::array::from_fn(|_| integer(0)),
    ))
}

/// The flat through `point` along the integer `directions`, linearly independent, written as
/// [`location`] writes it: the solutions of n·x = n·point for the normals n of the directions.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where a direction or the constant does not fit.
pub(crate) fn flat<const N: usize>(
    point: &[BigFraction; N],
    directions: &[[i64; N]],
    operation: &'static str,
) -> Result<Coordinates<N>> {
    let (linear, constant) = flat_in(point, directions, Order::Backwards, operation)?;
    Ok(Coordinates {
        linear,
        constant: Vector::new(exact::to_rationals(&constant, operation)?),
    })
}

/// [`flat`] in exact fractions, its constant zero in `order` as far as the flat allows.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where a direction does not fit.
fn flat_in<const N: usize>(
    point: &[BigFraction; N],
    directions: &[[i64; N]],
    order: Order,
    operation: &'static str,
) -> Result<(Matrix<i64, N>, [BigFraction; N])> {
    // Through the origin the solutions of n·x = 0 are the span of the directions, whose reduced
    // echelon form is that of the system, and every coordinate of the constant is zero.
    if point.iter().all(BigFraction::is_zero) {
        return subspace(directions, operation);
    }
    flat_solved(point, directions, order, operation)
}

/// [`flat_in`] by the solutions of n·x = n·point for the normals n of the directions.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where a direction does not fit.
fn flat_solved<const N: usize>(
    point: &[BigFraction; N],
    directions: &[[i64; N]],
    order: Order,
    operation: &'static str,
) -> Result<(Matrix<i64, N>, [BigFraction; N])> {
    let normals = nullspace(directions);
    let mut a: exact::Rows<N> = std::array::from_fn(|_| std::array::from_fn(|_| integer(0)));
    let mut t: [BigFraction; N] = std::array::from_fn(|_| integer(0));
    for (k, n) in normals.iter().enumerate() {
        a[k] = n.map(integer);
        t[k] = n
            .iter()
            .zip(point)
            .fold(integer(0), |s, (&c, x)| s.add(&integer(c).mul(x)));
    }
    location_in(&a, &t, order, operation)
}

/// The directions of a location: its non-zero columns, in their order.
pub(crate) fn directions<const N: usize>(location: &Coordinates<N>) -> Vec<[i64; N]> {
    columns(&location.linear)
}

/// The non-zero columns of a matrix, in their order.
fn columns<const N: usize>(linear: &Matrix<i64, N>) -> Vec<[i64; N]> {
    let rows = linear.rows();
    (0..N)
        .map(|j| std::array::from_fn(|i| rows[i][j]))
        .filter(|d: &[i64; N]| d.iter().any(|&x| x != 0))
        .collect()
}

/// A translation as the change of the constant of a location, with the translation itself.
pub(crate) type Shift<const N: usize> = ([Rational; N], [BigFraction; N]);

/// The classes of the translations `generators` modulo ℤ in the coordinates where `wraps`
/// holds, each the sum of generators brought into [0, 1) there, with the translation it is.
///
/// # Panics
///
/// Where a generator moves a coordinate that does not wrap, so that the classes are infinitely
/// many, a fault of the caller in the crate.
pub(crate) fn classes<const N: usize>(
    generators: &[Shift<N>],
    wraps: impl Fn(usize) -> bool,
) -> Vec<Shift<N>> {
    let zero: [BigFraction; N] = std::array::from_fn(|_| integer(0));
    let mut found: Vec<Shift<N>> = vec![([Rational::ZERO; N], zero)];
    let mut i = 0;
    while i < found.len() {
        for (g, s) in generators {
            let (x, t) = &found[i];
            let mut sum = [Rational::ZERO; N];
            let mut shift = exact::sum(t, s);
            for j in 0..N {
                let y = x[j].checked_add(g[j]).expect(DATA);
                if wraps(j) {
                    let f = y.floor();
                    sum[j] = y.fract();
                    shift[j] = shift[j].minus_multiple(&BigInt::from_i64(f), 1);
                } else {
                    assert!(
                        y.is_zero(),
                        "a translation of a group of the catalogue moves its elements only \
                         along the periodic coordinates"
                    );
                }
            }
            if !found.iter().any(|(y, _)| *y == sum) {
                found.push((sum, shift));
            }
        }
        i += 1;
    }
    found
}

/// The least translate of a location modulo the lattice and the further translations
/// `centring`: of its translates whose constant has its periodic coordinates in [0, 1), the one
/// whose constant is least, its coordinates compared from the last backwards; with the
/// translation that moves the location onto it.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where the constant does not fit, which happens
/// only in a coordinate that is not periodic, or where an entry of the map of the changes of the
/// constant, their common denominator or an entry of the Hermite normal form of their lattice
/// does not fit.
pub(crate) fn least_translate<const N: usize>(
    location: &Coordinates<N>,
    lattice: &TranslationLattice<N>,
    centring: &[Vector<Rational, N>],
) -> Result<(Vector<Rational, N>, [BigFraction; N])> {
    let (x, shift) = least_translate_in(
        &location.linear,
        &exact::components(location.constant.components()),
        lattice,
        centring,
        Order::Backwards,
    )?;
    Ok((Vector::new(exact::to_rationals(&x, OPERATION)?), shift))
}

/// The change of the constant of a flat along the directions of `linear`, written as
/// [`location`] writes it with its constant zero in `order` as far as the flat allows, by a
/// translation s: the constant of the flat through s, linear in s. Its zero coordinates I are
/// those the rule sets to 0, each in the order whose equation xᵢ = 0 is independent of the
/// equations of the flat and of those before: the coordinates whose rows of the directions are
/// independent of the rows before. With A the matrix of the directions and of the unit vectors
/// of the other coordinates J, s = Σ tₖ·dₖ + Σ yⱼ·eⱼ, and the constant is Σ yⱼ·eⱼ, read from A⁻¹·s.
/// The directions are linearly independent, so that I has as many coordinates as there are
/// directions and A is invertible.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where an entry of A⁻¹ does not fit.
///
/// # Panics
///
/// Where the directions are linearly dependent, a fault of the caller in the crate.
fn constant_change<const N: usize>(
    linear: &Matrix<i64, N>,
    order: Order,
) -> Result<Matrix<Rational, N>> {
    let along = columns(linear);
    let rows = linear.rows();
    let mut zero: Vec<usize> = Vec::new();
    for i in order.coordinates(N) {
        if zero.len() == along.len() {
            break;
        }
        let mut candidate: Vec<[i64; N]> = zero.iter().map(|&j| rows[j]).collect();
        candidate.push(rows[i]);
        if exact::integer_rank(&candidate) > zero.len() {
            zero.push(i);
        }
    }
    assert_eq!(
        zero.len(),
        along.len(),
        "the directions of a flat are linearly independent"
    );
    let others: Vec<usize> = (0..N).filter(|j| !zero.contains(j)).collect();
    let mut a = [[0; N]; N];
    for (c, d) in along.iter().enumerate() {
        for (row, &x) in a.iter_mut().zip(d) {
            row[c] = x;
        }
    }
    for (m, &j) in others.iter().enumerate() {
        a[j][along.len() + m] = 1;
    }
    let inverse = Matrix::new(a).inverse()?;
    let mut change = [[Rational::ZERO; N]; N];
    for (m, &j) in others.iter().enumerate() {
        change[j] = inverse.rows()[along.len() + m];
    }
    Ok(Matrix::new(change))
}

/// [`least_translate`] of the flat with the directions of `linear` through `constant`, its
/// constant zero in `order` as far as the flat allows, in exact fractions: of its translates whose
/// constant has its periodic coordinates in [0, 1), the one whose constant is least, its
/// coordinates compared in `order`.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where an entry of the map of the changes of the
/// constant, their common denominator or an entry of the Hermite normal form of their lattice
/// does not fit.
fn least_translate_in<const N: usize>(
    linear: &Matrix<i64, N>,
    constant: &[BigFraction; N],
    lattice: &TranslationLattice<N>,
    centring: &[Vector<Rational, N>],
    order: Order,
) -> Result<([BigFraction; N], [BigFraction; N])> {
    // A translation s changes the constant by the constant of the flat through s, linear in s.
    let change_of = constant_change(linear, order)?;
    // A coordinate is free where the constant is not zero by the rule: a unit vector along it
    // changes the constant by itself.
    let mut free = [false; N];
    let mut generators: Vec<Shift<N>> = Vec::new();
    for (j, f) in free.iter_mut().enumerate() {
        let unit: [BigFraction; N] = std::array::from_fn(|i| integer(i64::from(i == j)));
        let change: [Rational; N] = std::array::from_fn(|i| change_of.rows()[i][j]);
        *f = change.iter().enumerate().all(|(i, &x)| {
            x == if i == j {
                Rational::ONE
            } else {
                Rational::ZERO
            }
        });
        if !*f && lattice.periodic(j) {
            generators.push((change, unit));
        }
    }
    for tau in centring {
        let change = *change_of.checked_apply(tau).expect(DATA).components();
        generators.push((change, exact::components(tau.components())));
    }
    let wraps = |j: usize| free[j] && lattice.periodic(j);
    // The changes of the constant form, in the coordinates that wrap, a lattice Λ ⊇ ℤʷ (each unit
    // vector there changes the constant by itself), scaled by the common denominator d to
    // integers. In the Hermite normal form of dΛ, its coordinates taken in the order, each row
    // reduces its pivot coordinate into [0, pivot/d) and keeps the coordinates before it: the
    // constant reduced along the rows in order is the least of its translates compared in the
    // order, without enumerating the classes, which may be many.
    let wrap: Vec<usize> = order
        .coordinates(N)
        .into_iter()
        .filter(|&j| wraps(j))
        .collect();
    let mut all: Vec<Shift<N>> = generators;
    for (change, _) in &all {
        for j in (0..N).filter(|&j| !wraps(j)) {
            assert!(
                change[j].is_zero(),
                "a translation of a group of the catalogue moves its elements only along the \
                 periodic coordinates"
            );
        }
    }
    for &j in &wrap {
        let mut change = [Rational::ZERO; N];
        change[j] = Rational::ONE;
        let shift: [BigFraction; N] = std::array::from_fn(|i| integer(i64::from(i == j)));
        all.push((change, shift));
    }
    let d = all
        .iter()
        .flat_map(|(c, _)| wrap.iter().map(|&j| c[j].denom()))
        .try_fold(1_i64, |l, x| {
            crate::math::integer::lcm_i64(l, x).ok_or_else(overflow)
        })?;
    let w = wrap.len();
    let rows = all
        .iter()
        .enumerate()
        .map(|(m, (change, _))| {
            let mut row = Vec::with_capacity(w + all.len());
            for &j in &wrap {
                row.push(
                    change[j]
                        .numer()
                        .checked_mul(d / change[j].denom())
                        .ok_or_else(overflow)?,
                );
            }
            row.extend((0..all.len()).map(|k| i64::from(k == m)));
            Ok(row)
        })
        .collect::<Result<Vec<Vec<i64>>>>()?;
    let form = hermite(&rows, w + all.len())?;
    let mut x = constant.clone();
    let mut shift: [BigFraction; N] = std::array::from_fn(|_| integer(0));
    let scale = integer(d);
    for (row, &pivot) in form.basis.iter().zip(&form.pivots) {
        if pivot >= w {
            break;
        }
        let k = x[wrap[pivot]].mul(&scale).floor_quotient(row[pivot]);
        if k.is_zero() {
            continue;
        }
        let k = BigFraction::integer(&k);
        for (c, &j) in wrap.iter().enumerate() {
            let change = integer(row[c]).div(&scale).expect("d is not zero");
            x[j] = x[j].sub(&k.mul(&change)).lowest();
        }
        for (coefficient, (_, s)) in row[w..].iter().zip(&all) {
            if *coefficient != 0 {
                for (t, si) in shift.iter_mut().zip(s) {
                    *t = t.sub(&k.mul(&integer(*coefficient)).mul(si)).lowest();
                }
            }
        }
    }
    Ok((x.map(|c| c.lowest()), shift))
}

/// The lattice translations t of one operation (W, w + t) of each class with one location modulo
/// the lattice: one t per coset of the lattice L modulo (I − W)L + (L ∩ ker(I − W)), in the
/// periodic coordinates the box of the diagonal of the Hermite normal form of that sublattice.
pub(crate) fn representatives<const N: usize>(
    w: &Matrix<i64, N>,
    lattice: &TranslationLattice<N>,
) -> Vec<[i64; N]> {
    let periodic: Vec<usize> = (0..N).filter(|&j| lattice.periodic(j)).collect();
    let r = periodic.len();
    if r == 0 {
        return vec![[0; N]];
    }
    let rows = w.rows();
    for &j in &periodic {
        assert!(
            (0..N).all(|i| lattice.periodic(i) || rows[i][j] == 0),
            "an operation of a group of the catalogue keeps its lattice"
        );
    }
    // (I − W)e_j in the periodic coordinates.
    let images: Vec<Vec<i64>> = periodic
        .iter()
        .map(|&j| {
            periodic
                .iter()
                .map(|&i| i64::from(i == j) - rows[i][j])
                .collect()
        })
        .collect();
    // L ∩ ker(I − W): the integer combinations of the images that vanish.
    let kernel = relations(&images, r).expect(DATA);
    let generators: Vec<Vec<i64>> = images.iter().cloned().chain(kernel).collect();
    let form = hermite(&generators, r).expect(DATA);
    assert_eq!(
        form.pivots,
        (0..r).collect::<Vec<_>>(),
        "the classes of the operations of a coset are finitely many"
    );
    let mut out = vec![[0; N]];
    for (i, &j) in periodic.iter().enumerate() {
        out = out
            .into_iter()
            .flat_map(|t| {
                (0..form.basis[i][i]).map(move |k| {
                    let mut t = t;
                    t[j] = k;
                    t
                })
            })
            .collect();
    }
    out
}

/// A fixed set with all its lattice translates: a flat of points, written as its least translate
/// modulo the lattice ([`least_translate`]), so that two are equal exactly when they are
/// translates of each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FixedSet<const N: usize> {
    location: Coordinates<N>,
}

impl<const N: usize> FixedSet<N> {
    /// The flat of a location with all its lattice translates.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where its least translate does not fit.
    pub(crate) fn new(location: &Coordinates<N>, lattice: &TranslationLattice<N>) -> Result<Self> {
        let constant = exact::components(location.constant.components());
        Self::of(&Flat::new(
            location.linear,
            &constant,
            lattice,
            Order::Backwards,
        )?)
    }

    /// The fixed set of an exact flat, its constant converted.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where the constant does not fit.
    fn of(flat: &Flat<N>) -> Result<Self> {
        Ok(Self {
            location: Coordinates {
                linear: flat.linear,
                constant: Vector::new(exact::to_rationals(&flat.constant, OPERATION)?),
            },
        })
    }

    /// The set as an exact flat, its constant zero from the last coordinate backwards.
    fn exact(&self) -> Flat<N> {
        Flat {
            linear: self.location.linear,
            constant: exact::components(self.location.constant.components()),
            order: Order::Backwards,
        }
    }

    /// A point with all its lattice translates.
    ///
    /// # Errors
    ///
    /// As [`new`](Self::new).
    #[cfg(test)]
    pub(crate) fn point(x: &Vector<Rational, N>, lattice: &TranslationLattice<N>) -> Result<Self> {
        Self::new(
            &Coordinates {
                linear: Matrix::zero(),
                constant: *x,
            },
            lattice,
        )
    }

    /// The constant of the least translate, a point of the set.
    pub(crate) fn constant(&self) -> Vector<Rational, N> {
        self.location.constant
    }

    /// The directions, the non-zero columns of the location.
    pub(crate) fn directions(&self) -> Vec<[i64; N]> {
        directions(&self.location)
    }

    /// The image under an operation, with all its lattice translates.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where the image does not fit.
    pub(crate) fn image<W: TranslationPart<N>>(
        &self,
        op: &SymOp<N, NonMagnetic, W>,
        lattice: &TranslationLattice<N>,
    ) -> Result<Self> {
        // A set through the origin and an operation without translation: W·0 + 0 = 0.
        let point = if self.is_linear_under(op) {
            std::array::from_fn(|_| integer(0))
        } else {
            image(
                op,
                &exact::components(self.location.constant.components()),
                lattice,
            )
        };
        let along = self
            .directions()
            .iter()
            .map(|d| {
                op.linear_part()
                    .checked_apply(&Vector::new(*d))
                    .map(|v| *v.components())
            })
            .collect::<Result<Vec<_>>>()?;
        Self::new(&flat(&point, &along, OPERATION)?, lattice)
    }

    /// Whether the operation, with some lattice translation, fixes every point of the set: it
    /// keeps each direction and fixes a point modulo the lattice.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where the lattice translation does not fit.
    pub(crate) fn is_fixed_by<T: TimeReversal, W: TranslationPart<N>>(
        &self,
        op: &SymOp<N, T, W>,
        lattice: &TranslationLattice<N>,
    ) -> Result<bool> {
        for d in self.directions() {
            let d = Vector::new(d);
            if op.linear_part().checked_apply(&d)? != d {
                return Ok(false);
            }
        }
        // W·0 + 0 = 0: the origin is fixed without a lattice translation.
        if self.is_linear_under(op) {
            return Ok(true);
        }
        let x = exact::components(self.location.constant.components());
        Ok(fixing(op, &x, lattice)?.is_some())
    }

    /// Whether the set passes through the origin and the operation has no translation part, so
    /// that the operation acts on it as its linear part on a subspace.
    fn is_linear_under<T: TimeReversal, W: TranslationPart<N>>(&self, op: &SymOp<N, T, W>) -> bool {
        self.location.constant.is_zero() && op.translation_vector().is_zero()
    }

    /// The whole space, the fixed set of the identity.
    pub(crate) fn whole() -> Self {
        Self {
            location: Coordinates {
                linear: Matrix::identity(),
                constant: Vector::zero(),
            },
        }
    }

    /// The location of the least translate: its directions in the columns of their first
    /// non-zero components, its constant [`constant`](Self::constant).
    pub(crate) fn location(&self) -> &Coordinates<N> {
        &self.location
    }

    /// The flats of the set whose points the operation (W, w) fixes with a lattice translation,
    /// each with all its lattice translates, once modulo the lattice; the set itself where the
    /// operation fixes all of it ([`Flat::fixed_by`]).
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where a value on the way or a flat does not
    /// fit.
    ///
    /// # Panics
    ///
    /// As [`Flat::fixed_by`].
    pub(crate) fn fixed_by<W: TranslationPart<N>>(
        &self,
        op: &SymOp<N, NonMagnetic, W>,
        lattice: &TranslationLattice<N>,
    ) -> Result<Vec<Self>> {
        let w = exact::components(op.translation_vector().components());
        self.exact()
            .fixed_by(op.linear_part(), &w, lattice)?
            .iter()
            .map(Self::of)
            .collect()
    }

    /// The points x with a·x = t for the equations (a, t) of `system`, with all their lattice
    /// translates.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where the flat does not fit.
    ///
    /// # Panics
    ///
    /// Where the equations have no solution, a fault of the caller in the crate.
    pub(crate) fn solutions(
        system: Vec<Equation<N>>,
        lattice: &TranslationLattice<N>,
    ) -> Result<Self> {
        Self::of(&Flat::solutions(system, lattice, Order::Backwards)?)
    }

    /// The dimension of the flat: the number of its directions.
    pub(crate) fn dimension(&self) -> usize {
        self.directions().len()
    }
}

/// A flat of points with all its lattice translates, in exact fractions: its directions, and as
/// its constant the least of its translates ([`least_translate`]) in an order, so that two are
/// equal exactly when they are translates of each other. The engine of the fixed sets: the
/// [`FixedSet`]s of symmetry elements and Wyckoff positions are its flats converted, and the
/// origins of an identification its flats in the order from the first coordinate on.
#[derive(Debug, Clone)]
pub(crate) struct Flat<const N: usize> {
    linear: Matrix<i64, N>,
    constant: [BigFraction; N],
    order: Order,
}

impl<const N: usize> PartialEq for Flat<N> {
    fn eq(&self, other: &Self) -> bool {
        self.linear == other.linear
            && self
                .constant
                .iter()
                .zip(&other.constant)
                .all(|(a, b)| a.cmp_value(b).is_eq())
    }
}

impl<const N: usize> Flat<N> {
    /// The whole space, the fixed set of the identity, its coordinates compared in `order`.
    pub(crate) fn whole(order: Order) -> Self {
        Self {
            linear: Matrix::identity(),
            constant: std::array::from_fn(|_| integer(0)),
            order,
        }
    }

    /// The flat along the directions of `linear` through `constant`, with all its lattice
    /// translates.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where a value of its least translate does not
    /// fit.
    fn new(
        linear: Matrix<i64, N>,
        constant: &[BigFraction; N],
        lattice: &TranslationLattice<N>,
        order: Order,
    ) -> Result<Self> {
        // Without a periodic coordinate, the only translate is the flat itself; through the
        // origin, its constant is 0, the least value of each coordinate in [0, 1), and stays.
        let through_origin = constant.iter().all(BigFraction::is_zero);
        let constant = if !through_origin && (0..N).any(|j| lattice.periodic(j)) {
            least_translate_in(&linear, constant, lattice, &[], order)?.0
        } else {
            constant.clone().map(|c| c.lowest())
        };
        Ok(Self {
            linear,
            constant,
            order,
        })
    }

    /// The constant: the least point of the flat and its translates in [0, 1) in the periodic
    /// coordinates, compared in the order of the flat.
    pub(crate) fn constant(&self) -> &[BigFraction; N] {
        &self.constant
    }

    /// The flats of the set whose points the operation (W, w) fixes with a lattice translation,
    /// each with all its lattice translates, once modulo the lattice; the set itself where the
    /// operation fixes all of it. Every value on the way is exact.
    ///
    /// The points x = c + D·s of the set with W·x + w = x + t for a lattice vector t: with
    /// M = (W − I)·D and e = (W − I)·c + w, M·s = t − e, which has a solution where t lies in the
    /// lattice and in e + span M, a coset t₀ + K of the lattice K of the lattice vectors in span M.
    /// A lattice vector ℓ along the set moves the solutions of t onto those of t + (W − I)·ℓ, so
    /// one t of each coset of K modulo (W − I)·(L ∩ span D) gives one flat of each class modulo
    /// the lattice; in the coordinates of K the box of the diagonal of the Hermite normal form of
    /// that sublattice holds one of each. A vector t of the lattice has n·t an integer for every
    /// integer normal n of span M, so that there is none where an n·e is not.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where an integer n·e, an entry of a Hermite
    /// normal form, a lattice translation or a value of a least translate does not fit.
    ///
    /// # Panics
    ///
    /// Where the classes are infinitely many, which no lattice of the catalogue, spanned by basis
    /// vectors of the coordinate system and kept by the operations, gives.
    pub(crate) fn fixed_by(
        &self,
        w: &Matrix<i64, N>,
        translation: &[BigFraction; N],
        lattice: &TranslationLattice<N>,
    ) -> Result<Vec<Self>> {
        // Through the origin, under an operation without translation and without a periodic
        // coordinate, there is no lattice translation to choose: the one flat fixed is the
        // subspace of the set that W fixes pointwise, the solutions of the homogeneous system
        // that the general computation solves for its one lattice translation t = 0.
        if self.constant.iter().all(BigFraction::is_zero)
            && translation.iter().all(BigFraction::is_zero)
            && !(0..N).any(|j| lattice.periodic(j))
        {
            return Ok(vec![self.fixed_subspace(w)?]);
        }
        self.fixed_by_translations(w, translation, lattice)
    }

    /// The subspace of a set through the origin that W fixes pointwise: the solutions of n·x = 0
    /// for the normals n of the set and of (I − W)·x = 0.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where an entry of I − W or a direction does
    /// not fit.
    fn fixed_subspace(&self, w: &Matrix<i64, N>) -> Result<Self> {
        let mut equations = nullspace(&columns(&self.linear));
        for (i, wi) in w.rows().iter().enumerate() {
            let mut row = [0; N];
            for (k, x) in row.iter_mut().enumerate() {
                *x = i64::from(i == k).checked_sub(wi[k]).ok_or_else(overflow)?;
            }
            equations.push(row);
        }
        let (linear, constant) =
            subspace(&exact::integer_nullspace(&equations, OPERATION)?, OPERATION)?;
        Ok(Self {
            linear,
            constant,
            order: self.order,
        })
    }

    /// [`fixed_by`](Self::fixed_by) by the lattice translations t of (W, w + t), for every flat.
    ///
    /// # Errors
    ///
    /// As [`fixed_by`](Self::fixed_by).
    ///
    /// # Panics
    ///
    /// As [`fixed_by`](Self::fixed_by).
    fn fixed_by_translations(
        &self,
        w: &Matrix<i64, N>,
        translation: &[BigFraction; N],
        lattice: &TranslationLattice<N>,
    ) -> Result<Vec<Self>> {
        let w = w.rows();
        let minus_identity = |v: &[i64; N]| minus_identity(w, v);
        let along = columns(&self.linear);
        let images = along
            .iter()
            .map(minus_identity)
            .collect::<Result<Vec<_>>>()?;
        // The normals of span M and of the set: a vector t lies in e + span M where n·t = n·e
        // for every normal n of span M.
        let normals = nullspace(&images);
        let normals_of_set = nullspace(&along);
        let c = &self.constant;
        // e = (W − I)·c + w.
        let e: [BigFraction; N] = std::array::from_fn(|i| {
            (0..N).fold(translation[i].sub(&c[i]), |s, k| {
                s.add(&integer(w[i][k]).mul(&c[k]))
            })
        });
        let periodic: Vec<usize> = (0..N).filter(|&j| lattice.periodic(j)).collect();
        let r = periodic.len();
        // n·e for each normal, an integer where a lattice vector solves n·t = n·e.
        let mut values: Vec<i64> = Vec::with_capacity(normals.len());
        for n in &normals {
            let value = dot_exact(n, &e);
            if !value.is_integer() {
                return Ok(Vec::new());
            }
            values.push(value.to_i64().ok_or_else(overflow)?);
        }
        // The integer relations λ₀·(−n·e) + Σ λⱼ·nⱼ = 0: those with λ₀ = 1 are the solutions t,
        // those with λ₀ = 0 the lattice K.
        let mut rows: Vec<Vec<i64>> = vec![
            values
                .iter()
                .map(|v| v.checked_neg().ok_or_else(overflow))
                .collect::<Result<_>>()?,
        ];
        for &j in &periodic {
            rows.push(normals.iter().map(|n| n[j]).collect());
        }
        let form = hermite(&relations(&rows, normals.len())?, r + 1)?;
        if form.pivots.first() != Some(&0) || form.basis[0][0] != 1 {
            return Ok(Vec::new());
        }
        let particular: Vec<i64> = form.basis[0][1..].to_vec();
        let kernel: Vec<(Vec<i64>, usize)> = form.basis[1..]
            .iter()
            .zip(&form.pivots[1..])
            .map(|(row, &p)| (row[1..].to_vec(), p - 1))
            .collect();
        let sublattice = images_in(&periodic, &normals_of_set, &kernel, minus_identity)?;
        let q = kernel.len();
        let mut offsets: Vec<Vec<i64>> = vec![particular];
        if q > 0 {
            let classes = hermite(&sublattice, q)?;
            assert_eq!(
                classes.pivots,
                (0..q).collect::<Vec<_>>(),
                "the flats of a set fixed by an operation are finitely many modulo the lattice"
            );
            for (k, (row, _)) in kernel.iter().enumerate() {
                let mut next = Vec::new();
                for t in &offsets {
                    for a in 0..classes.basis[k][k] {
                        next.push(
                            t.iter()
                                .zip(row)
                                .map(|(&x, &y)| {
                                    a.checked_mul(y)
                                        .and_then(|ay| x.checked_add(ay))
                                        .ok_or_else(overflow)
                                })
                                .collect::<Result<Vec<i64>>>()?,
                        );
                    }
                }
                offsets = next;
            }
        }
        let mut out: Vec<Self> = Vec::new();
        for t in &offsets {
            // The points of the set, cut out by its normals, with (I − W)·x = w − t.
            let mut system: Vec<Equation<N>> = Vec::new();
            for n in &normals_of_set {
                system.push((n.map(integer), dot_exact(n, c)));
            }
            for (i, wi) in w.iter().enumerate() {
                let mut row: [BigFraction; N] = std::array::from_fn(|_| integer(0));
                for (k, x) in row.iter_mut().enumerate() {
                    *x = integer(i64::from(i == k).checked_sub(wi[k]).ok_or_else(overflow)?);
                }
                let ti = periodic.iter().position(|&j| j == i).map_or(0, |k| t[k]);
                system.push((row, translation[i].sub(&integer(ti))));
            }
            let set = Self::solutions(system, lattice, self.order)?;
            if !out.contains(&set) {
                out.push(set);
            }
        }
        Ok(out)
    }

    /// The points x with a·x = t for the equations (a, t) of `system`, with all their lattice
    /// translates, compared in `order`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where a direction or a value of the least
    /// translate does not fit.
    ///
    /// # Panics
    ///
    /// Where the equations have no solution, a fault of the caller in the crate.
    fn solutions(
        system: Vec<Equation<N>>,
        lattice: &TranslationLattice<N>,
        order: Order,
    ) -> Result<Self> {
        let (linear, constant) = solutions_in(system, order, OPERATION)?;
        Self::new(linear, &constant, lattice, order)
    }
}

/// n·x for an integer vector n and exact fractions x.
fn dot_exact<const N: usize>(n: &[i64; N], x: &[BigFraction; N]) -> BigFraction {
    n.iter()
        .zip(x)
        .fold(integer(0), |s, (&a, b)| s.add(&integer(a).mul(b)))
}

/// The index of the product of the elements `a` and `b` of a group, `b` applied first; none where
/// the product table of the group does not fit, so that the caller computes without it.
fn product<L: Law>(group: &Group<L>, a: usize, b: usize) -> Option<usize> {
    group.product(index(a), index(b)).ok().map(usize::from)
}

/// The index of h·c·h⁻¹ in a group; none where a product does not fit.
fn conjugate<L: Law>(group: &Group<L>, h: usize, c: usize) -> Option<usize> {
    product(
        group,
        product(group, h, c)?,
        usize::from(group.inverse(index(h))),
    )
}

/// An index of an element of a group as the group keeps it.
fn index(i: usize) -> u16 {
    u16::try_from(i).expect("the indices of a group are u16")
}

/// The orbit of a fixed set under the elements of a group: its distinct images, in the order in
/// which the elements of `order` reach them; for each element the index of its image in the
/// orbit; and the elements that fix the set pointwise, those whose test fits.
///
/// An element h that fixes the set pointwise, with a lattice translation, maps it onto itself
/// modulo the lattice, so that g and g·h map it onto the same image: the image is computed once
/// for each left coset of these elements, and the orbit is the same as from every element.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where an image does not fit.
fn orbit_of<const N: usize, W: TranslationPart<N>, L: Law<Element = SymOp<N, NonMagnetic, W>>>(
    e: &FixedSet<N>,
    group: &Group<L>,
    lattice: &TranslationLattice<N>,
    order: &[usize],
) -> Result<(Vec<FixedSet<N>>, Vec<usize>, Vec<usize>)> {
    let ops = group.elements();
    // An element whose test does not fit is left out: its images are computed.
    let pointwise: Vec<usize> = (0..ops.len())
        .filter(|&h| e.is_fixed_by(&ops[h], lattice).unwrap_or(false))
        .collect();
    let mut image_of: Vec<Option<usize>> = vec![None; ops.len()];
    let mut orbit: Vec<FixedSet<N>> = Vec::new();
    for &g in order {
        if image_of[g].is_some() {
            continue;
        }
        let y = e.image(&ops[g], lattice)?;
        let k = orbit.iter().position(|x| *x == y).unwrap_or_else(|| {
            orbit.push(y);
            orbit.len() - 1
        });
        image_of[g] = Some(k);
        for &h in &pointwise {
            if let Some(j) = product(group, g, h) {
                image_of[j].get_or_insert(k);
            }
        }
    }
    let image_of = image_of
        .into_iter()
        .map(|k| k.expect("`order` lists every operation"))
        .collect();
    Ok((orbit, image_of, pointwise))
}

/// The orbits of the fixed sets of the site groups other than the identity of a group, modulo the
/// lattice: from the whole space on, the flats of each representative fixed by an element that
/// does not fix all of it, each new one with its orbit, its images in the order in which the
/// elements of `order` reach them. A flat F so found is the fixed set of its site group:
/// F = F′ ∩ Fix(W, w) for a flat F′ = Fix(Stab F′) found before, so that Stab F holds Stab F′ and
/// (W, w), whose fixed sets meet in F (`docs/conventions.md`, "Wyckoff positions").
///
/// Elements whose flats are known are left out. A point holds no smaller flat, and an element that
/// fixes F pointwise fixes F alone. The flats of F fixed by (W, w)⁻¹ are those fixed by (W, w);
/// those fixed by h·(W, w)·h⁻¹, for an element h that maps F onto itself modulo the lattice, are
/// the images under h of those fixed by (W, w), and lie in the same orbits.
///
/// # Errors
///
/// The first error of [`FixedSet::fixed_by`] or of an image.
pub(crate) fn special_orbits<
    const N: usize,
    W: TranslationPart<N>,
    L: Law<Element = SymOp<N, NonMagnetic, W>>,
>(
    group: &Group<L>,
    lattice: &TranslationLattice<N>,
    order: &[usize],
) -> Result<Vec<Vec<FixedSet<N>>>> {
    let ops = group.elements();
    let mut orbits: Vec<Vec<FixedSet<N>>> = Vec::new();
    // Each set with the elements that map it onto itself modulo the lattice and those that fix it
    // pointwise.
    let mut queue: Vec<(FixedSet<N>, Vec<usize>, Vec<usize>)> =
        vec![(FixedSet::whole(), (0..ops.len()).collect(), Vec::new())];
    let mut i = 0;
    while i < queue.len() {
        let (f, onto_itself, pointwise) = queue[i].clone();
        i += 1;
        if f.dimension() == 0 {
            continue;
        }
        let mut known = vec![false; ops.len()];
        for h in pointwise {
            known[h] = true;
        }
        for (a, op) in ops.iter().enumerate() {
            if known[a] || *op.linear_part() == Matrix::identity() {
                continue;
            }
            for c in [a, usize::from(group.inverse(index(a)))] {
                for &h in &onto_itself {
                    if let Some(j) = conjugate(group, h, c) {
                        known[j] = true;
                    }
                }
            }
            for g in f.fixed_by(op, lattice)? {
                if g != f && !orbits.iter().any(|o| o.contains(&g)) {
                    let (orbit, image_of, pointwise) = orbit_of(&g, group, lattice, order)?;
                    let own = orbit
                        .iter()
                        .position(|x| *x == g)
                        .expect("a set lies in its orbit");
                    let onto_itself = (0..ops.len()).filter(|&j| image_of[j] == own).collect();
                    orbits.push(orbit);
                    queue.push((g, onto_itself, pointwise));
                }
            }
        }
    }
    Ok(orbits)
}

/// The fixed sets of the site groups other than the identity of a group modulo the lattice
/// ([`special_orbits`]), each with the order of its site group, the elements that fix it
/// pointwise.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where a flat, an image or a lattice translation
/// does not fit.
pub(crate) fn special_sets<
    const N: usize,
    W: TranslationPart<N>,
    L: Law<Element = SymOp<N, NonMagnetic, W>>,
>(
    group: &Group<L>,
    lattice: &TranslationLattice<N>,
) -> Result<Vec<(FixedSet<N>, usize)>> {
    let ops = group.elements();
    let order: Vec<usize> = (0..ops.len()).collect();
    let orbits = special_orbits(group, lattice, &order)?;
    let mut out = Vec::new();
    for orbit in orbits {
        // The site groups of an orbit are conjugate, of one order.
        let order =
            crate::group::action::stabiliser(ops, |op| orbit[0].is_fixed_by(op, lattice))?.len();
        out.extend(orbit.into_iter().map(|e| (e, order)));
    }
    Ok(out)
}

/// The error of a value that does not fit.
fn overflow() -> crate::Error {
    crate::Error::Overflow {
        operation: OPERATION,
    }
}

/// The descriptions of the operations (W, w + t) other than translations, one t of each class of
/// [`representatives`] for each operation, with the index of the operation: one location of
/// each class modulo the lattice.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where a description does not fit.
pub(crate) fn coset_descriptions<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    ops: &[SymOp<N, T, W>],
    lattice: &TranslationLattice<N>,
) -> Result<Vec<(usize, AffineOperationDescription<N>)>> {
    let mut out = Vec::new();
    for (i, op) in ops.iter().enumerate() {
        if *op.linear_part() == Matrix::identity() {
            continue;
        }
        for t in representatives(op.linear_part(), lattice) {
            let w = op
                .translation_vector()
                .checked_add(&Vector::new(t).to_rational()?)?;
            out.push((i, describe_parts(op.linear_part(), w)?));
        }
    }
    Ok(out)
}

/// (W − I)·v for an integer vector v, with W given by its rows.
fn minus_identity<const N: usize>(w: &[[i64; N]; N], v: &[i64; N]) -> Result<[i64; N]> {
    let mut out = [0; N];
    for (i, o) in out.iter_mut().enumerate() {
        let mut sum: i128 = -i128::from(v[i]);
        for (k, &x) in v.iter().enumerate() {
            sum += i128::from(w[i][k]) * i128::from(x);
        }
        *o = i64::try_from(sum).map_err(|_| overflow())?;
    }
    Ok(out)
}

/// The lattice L ∩ span D of a set with the normals `normals_of_set`, in the `periodic`
/// coordinates, mapped by W − I (`minus_identity`) into the coordinates of the lattice K of the
/// translations that fix the set, whose basis `kernel` gives in echelon form with its pivots.
fn images_in<const N: usize>(
    periodic: &[usize],
    normals_of_set: &[[i64; N]],
    kernel: &[(Vec<i64>, usize)],
    minus_identity: impl Fn(&[i64; N]) -> Result<[i64; N]>,
) -> Result<Vec<Vec<i64>>> {
    let columns: Vec<Vec<i64>> = periodic
        .iter()
        .map(|&j| normals_of_set.iter().map(|n| n[j]).collect())
        .collect();
    let mut sublattice: Vec<Vec<i64>> = Vec::new();
    for l in relations(&columns, normals_of_set.len())? {
        let mut v = [0; N];
        for (&j, &x) in periodic.iter().zip(&l) {
            v[j] = x;
        }
        let image = minus_identity(&v)?;
        let mut rest: Vec<i64> = periodic.iter().map(|&j| image[j]).collect();
        let mut coordinates = Vec::with_capacity(kernel.len());
        for (row, p) in kernel {
            let a = rest[*p] / row[*p];
            assert_eq!(
                rest[*p] % row[*p],
                0,
                "the image of a lattice vector along the set lies in K"
            );
            for (x, &y) in rest.iter_mut().zip(row) {
                *x = a
                    .checked_mul(y)
                    .and_then(|ay| x.checked_sub(ay))
                    .ok_or_else(overflow)?;
            }
            coordinates.push(a);
        }
        assert!(
            rest.iter().all(|&x| x == 0),
            "the image of a lattice vector along the set lies in K"
        );
        sublattice.push(coordinates);
    }
    Ok(sublattice)
}

#[cfg(test)]
pub(crate) mod tests;
